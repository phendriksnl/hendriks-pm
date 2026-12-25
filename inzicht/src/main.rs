//! hendriks.pm inzicht: eerste-partij bezoekersstatistiek (POST-endpoints) en een beveiligd dashboard.

mod db;
mod geo;
mod ua;
mod util;

use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing_subscriber::EnvFilter;

use crate::db::{BezoekIn, VerwerkContext};
use crate::geo::GeoIp;
use crate::util::{constante_tijd_gelijk, herkomst_toegestaan, lokaal_datum, nu_ms};
use uuid::Uuid;

const SESSIE_COOKIE: &str = "hp_inzicht";
const SESSIE_DUUR_MS: i64 = 30 * 24 * 3600 * 1000;

#[derive(Clone)]
struct Config {
    listen: String,
    db: PathBuf,
    web: PathBuf,
    gebruiker: String,
    wachtwoord: String,
    origins: Vec<String>,
    dbip_city: Option<String>,
    dbip_asn: Option<String>,
    bewaar_dagen: i64,
    cookie_secure: bool,
}

impl Config {
    fn uit_omgeving() -> Self {
        let env = |k: &str, standaard: &str| std::env::var(k).unwrap_or_else(|_| standaard.to_string());
        let origins = env("INZICHT_ORIGINS", "hendriks.pm,www.hendriks.pm,patrick.barfu.nl,localhost,127.0.0.1")
            .split(',')
            .map(|s| s.trim().trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        Self {
            listen: env("INZICHT_LISTEN", "127.0.0.1:8091"),
            db: PathBuf::from(env("INZICHT_DB", "inzicht.sqlite")),
            web: PathBuf::from(env("INZICHT_WEB", "dist/inzicht")),
            gebruiker: env("INZICHT_GEBRUIKER", "patrick"),
            wachtwoord: std::env::var("INZICHT_WACHTWOORD").unwrap_or_default(),
            origins,
            dbip_city: std::env::var("INZICHT_DBIP_CITY").ok(),
            dbip_asn: std::env::var("INZICHT_DBIP_ASN").ok(),
            bewaar_dagen: env("INZICHT_BEWAAR_DAGEN", "730").parse().unwrap_or(730),
            cookie_secure: !matches!(
                env("INZICHT_COOKIE_SECURE", "true").to_ascii_lowercase().as_str(),
                "false" | "0" | "nee" | "no"
            ),
        }
    }
}

struct RateVenster {
    start: Instant,
    aantal: u32,
}

struct RateLimiter {
    per_sleutel: HashMap<String, RateVenster>,
    laatste_opruim: Instant,
}

impl RateLimiter {
    fn nieuw() -> Self {
        Self { per_sleutel: HashMap::new(), laatste_opruim: Instant::now() }
    }

    fn mag(&mut self, sleutel: &str, max_per_minuut: u32) -> bool {
        let nu = Instant::now();
        if nu.duration_since(self.laatste_opruim) > Duration::from_secs(300) {
            self.per_sleutel.retain(|_, v| nu.duration_since(v.start) < Duration::from_secs(120));
            self.laatste_opruim = nu;
        }
        let venster = self.per_sleutel.entry(sleutel.to_string()).or_insert(RateVenster { start: nu, aantal: 0 });
        if nu.duration_since(venster.start) >= Duration::from_secs(60) {
            venster.start = nu;
            venster.aantal = 0;
        }
        venster.aantal += 1;
        venster.aantal <= max_per_minuut
    }
}

#[derive(Clone)]
struct App {
    cfg: Arc<Config>,
    db: Arc<Mutex<rusqlite::Connection>>,
    geo: Arc<GeoIp>,
    limiter: Arc<Mutex<RateLimiter>>,
}

fn client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    // Aan de rand (Caddy op de cloud-edge) gezet uit het echte remote-adres; niet door de bezoeker te spoofen.
    if let Some(rand) = headers.get("x-bezoeker-ip").and_then(|v| v.to_str().ok()) {
        if let Ok(ip) = rand.trim().parse::<IpAddr>() {
            return Some(ip);
        }
    }
    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        for deel in xff.split(',') {
            if let Ok(ip) = deel.trim().parse::<IpAddr>() {
                return Some(ip);
            }
        }
    }
    if let Some(real) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        if let Ok(ip) = real.trim().parse::<IpAddr>() {
            return Some(ip);
        }
    }
    None
}

fn auth_ok(headers: &HeaderMap, cfg: &Config) -> bool {
    if cfg.wachtwoord.is_empty() {
        return false;
    }
    let Some(kop) = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(encoded) = kop.strip_prefix("Basic ").or_else(|| kop.strip_prefix("basic ")) else {
        return false;
    };
    let Ok(bytes) = STANDARD.decode(encoded.trim()) else {
        return false;
    };
    let Ok(tekst) = String::from_utf8(bytes) else {
        return false;
    };
    let Some((gebruiker, wachtwoord)) = tekst.split_once(':') else {
        return false;
    };
    let ok_gebruiker = constante_tijd_gelijk(gebruiker.as_bytes(), cfg.gebruiker.as_bytes());
    let ok_wachtwoord = constante_tijd_gelijk(wachtwoord.as_bytes(), cfg.wachtwoord.as_bytes());
    ok_gebruiker & ok_wachtwoord
}

fn geen_toegang() -> Response {
    // Bewust geen WWW-Authenticate: het dashboard gebruikt een eigen loginpagina en
    // browsers moeten geen native Basic-Auth-popup krijgen.
    fout(StatusCode::UNAUTHORIZED, "Niet ingelogd")
}

fn cookie_token(headers: &HeaderMap) -> Option<String> {
    let koek = headers.get(header::COOKIE).and_then(|v| v.to_str().ok())?;
    for deel in koek.split(';') {
        let Some((naam, waarde)) = deel.trim().split_once('=') else {
            continue;
        };
        if naam.trim() != SESSIE_COOKIE {
            continue;
        }
        let waarde = waarde.trim();
        if (32..=128).contains(&waarde.len())
            && waarde.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Some(waarde.to_string());
        }
    }
    None
}

fn sessie_cookie(cfg: &Config, token: &str, max_age_sec: i64) -> String {
    format!(
        "{SESSIE_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age_sec}{}",
        if cfg.cookie_secure { "; Secure" } else { "" }
    )
}

fn ingelogd(app: &App, headers: &HeaderMap) -> bool {
    // Basic Auth blijft werken voor curl/scripts; browsers gebruiken de loginpagina + sessiecookie.
    if auth_ok(headers, &app.cfg) {
        return true;
    }
    if let Some(token) = cookie_token(headers) {
        if let Ok(conn) = app.db.lock() {
            return db::beheer_sessie_geldig(&conn, &token, nu_ms());
        }
    }
    false
}

fn beveilig_headers(mut antwoord: Response) -> Response {
    let h = antwoord.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    antwoord
}

fn fout(status: StatusCode, bericht: &str) -> Response {
    let mut antwoord = (status, Json(json!({ "fout": bericht }))).into_response();
    antwoord.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    antwoord
}

fn lege_ok() -> Response {
    let mut antwoord = StatusCode::NO_CONTENT.into_response();
    antwoord.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    antwoord
}

fn mag_van_herkomst(headers: &HeaderMap, app: &App) -> bool {
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    let referer = headers.get(header::REFERER).and_then(|v| v.to_str().ok());
    herkomst_toegestaan(origin, referer, &app.cfg.origins)
}

fn begrens(app: &App, headers: &HeaderMap, soort: &str, max: u32) -> bool {
    let ip = client_ip(headers).map(|ip| ip.to_string()).unwrap_or_else(|| "onbekend".into());
    let sleutel = format!("{soort}:{ip}");
    app.limiter.lock().map(|mut l| l.mag(&sleutel, max)).unwrap_or(false)
}

// ───────────────────────── collector ─────────────────────────

async fn bezoek(State(app): State<App>, headers: HeaderMap, body: Bytes) -> Response {
    if !mag_van_herkomst(&headers, &app) {
        return fout(StatusCode::FORBIDDEN, "herkomst niet toegestaan");
    }
    if !begrens(&app, &headers, "collector", 240) {
        return fout(StatusCode::TOO_MANY_REQUESTS, "te veel verzoeken");
    }
    let Ok(invoer) = serde_json::from_slice::<BezoekIn>(&body) else {
        return fout(StatusCode::BAD_REQUEST, "ongeldige JSON");
    };
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let ip = client_ip(&headers);
    let ctx = VerwerkContext { ua, ip, geo: &app.geo };
    let uitkomst = {
        let Ok(mut conn) = app.db.lock() else {
            return fout(StatusCode::INTERNAL_SERVER_ERROR, "database niet beschikbaar");
        };
        db::verwerk_bezoek(&mut conn, &invoer, &ctx)
    };
    match uitkomst {
        Ok(Some(uit)) => {
            let mut antwoord = Json(uit).into_response();
            antwoord.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            antwoord
        }
        Ok(None) => lege_ok(),
        Err(e) => {
            tracing::warn!("bezoek verwerken mislukt: {e}");
            fout(StatusCode::INTERNAL_SERVER_ERROR, "opslaan mislukt")
        }
    }
}

#[derive(Deserialize)]
struct VerblijfIn {
    #[serde(default)]
    bezoeker: String,
    #[serde(default)]
    weergave: String,
    #[serde(default)]
    duur: i64,
    #[serde(default)]
    scroll: i64,
}

async fn verblijf(State(app): State<App>, headers: HeaderMap, body: Bytes) -> Response {
    if !mag_van_herkomst(&headers, &app) {
        return fout(StatusCode::FORBIDDEN, "herkomst niet toegestaan");
    }
    if !begrens(&app, &headers, "collector", 240) {
        return fout(StatusCode::TOO_MANY_REQUESTS, "te veel verzoeken");
    }
    let Ok(invoer) = serde_json::from_slice::<VerblijfIn>(&body) else {
        return fout(StatusCode::BAD_REQUEST, "ongeldige JSON");
    };
    let resultaat = app
        .db
        .lock()
        .map_err(|_| "database niet beschikbaar".to_string())
        .and_then(|conn| db::verwerk_verblijf(&conn, &invoer.bezoeker, &invoer.weergave, invoer.duur, invoer.scroll));
    match resultaat {
        Ok(()) => lege_ok(),
        Err(e) => {
            tracing::warn!("verblijf verwerken mislukt: {e}");
            fout(StatusCode::INTERNAL_SERVER_ERROR, "opslaan mislukt")
        }
    }
}

#[derive(Deserialize)]
struct KlikIn {
    #[serde(default)]
    bezoeker: String,
    #[serde(default)]
    pad: String,
    #[serde(default)]
    doel: String,
    #[serde(default)]
    soort: String,
}

async fn klik(State(app): State<App>, headers: HeaderMap, body: Bytes) -> Response {
    if !mag_van_herkomst(&headers, &app) {
        return fout(StatusCode::FORBIDDEN, "herkomst niet toegestaan");
    }
    if !begrens(&app, &headers, "collector", 240) {
        return fout(StatusCode::TOO_MANY_REQUESTS, "te veel verzoeken");
    }
    let Ok(invoer) = serde_json::from_slice::<KlikIn>(&body) else {
        return fout(StatusCode::BAD_REQUEST, "ongeldige JSON");
    };
    let resultaat = app
        .db
        .lock()
        .map_err(|_| "database niet beschikbaar".to_string())
        .and_then(|conn| db::verwerk_klik(&conn, &invoer.bezoeker, &invoer.pad, &invoer.doel, &invoer.soort));
    match resultaat {
        Ok(()) => lege_ok(),
        Err(e) => {
            tracing::warn!("klik verwerken mislukt: {e}");
            fout(StatusCode::INTERNAL_SERVER_ERROR, "opslaan mislukt")
        }
    }
}

// ───────────────────────── dashboard ─────────────────────────

#[derive(Deserialize)]
struct LoginIn {
    #[serde(default)]
    gebruiker: String,
    #[serde(default)]
    wachtwoord: String,
}

async fn api_inloggen(State(app): State<App>, headers: HeaderMap, body: Bytes) -> Response {
    if !mag_van_herkomst(&headers, &app) {
        return fout(StatusCode::FORBIDDEN, "herkomst niet toegestaan");
    }
    if !begrens(&app, &headers, "login", 15) {
        return fout(StatusCode::TOO_MANY_REQUESTS, "te veel inlogpogingen; probeer het over een minuut opnieuw");
    }
    let Ok(invoer) = serde_json::from_slice::<LoginIn>(&body) else {
        return fout(StatusCode::BAD_REQUEST, "ongeldige JSON");
    };
    let ok_gebruiker = constante_tijd_gelijk(invoer.gebruiker.trim().as_bytes(), app.cfg.gebruiker.as_bytes());
    let ok_wachtwoord = constante_tijd_gelijk(invoer.wachtwoord.as_bytes(), app.cfg.wachtwoord.as_bytes());
    if app.cfg.wachtwoord.is_empty() || !(ok_gebruiker & ok_wachtwoord) {
        return fout(StatusCode::UNAUTHORIZED, "Onjuiste gebruikersnaam of wachtwoord.");
    }
    let token = format!(
        "{}{}",
        Uuid::new_v4().to_string().replace('-', ""),
        Uuid::new_v4().to_string().replace('-', "")
    );
    let verloopt = nu_ms() + SESSIE_DUUR_MS;
    let resultaat = app
        .db
        .lock()
        .map_err(|_| "database niet beschikbaar".to_string())
        .and_then(|conn| db::maak_beheer_sessie(&conn, &token, verloopt));
    match resultaat {
        Ok(()) => {
            let mut antwoord = Json(json!({ "ok": true })).into_response();
            if let Ok(cookie) = HeaderValue::from_str(&sessie_cookie(&app.cfg, &token, SESSIE_DUUR_MS / 1000)) {
                antwoord.headers_mut().insert(header::SET_COOKIE, cookie);
            }
            antwoord.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            antwoord
        }
        Err(e) => {
            tracing::warn!("beheerderssessie opslaan mislukt: {e}");
            fout(StatusCode::INTERNAL_SERVER_ERROR, "inloggen mislukt")
        }
    }
}

async fn api_uitloggen(State(app): State<App>, headers: HeaderMap) -> Response {
    if let Some(token) = cookie_token(&headers) {
        if let Ok(conn) = app.db.lock() {
            if let Err(e) = db::verwijder_beheer_sessie(&conn, &token) {
                tracing::warn!("beheerderssessie verwijderen mislukt: {e}");
            }
        }
    }
    let mut antwoord = lege_ok();
    if let Ok(cookie) = HeaderValue::from_str(&sessie_cookie(&app.cfg, "", 0)) {
        antwoord.headers_mut().insert(header::SET_COOKIE, cookie);
    }
    antwoord
}

fn dashboard_query(params: &HashMap<String, String>) -> i64 {
    db::parse_dagen(params.get("dagen").map(|s| s.as_str()))
}

async fn api_dashboard(
    State(app): State<App>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if !ingelogd(&app, &headers) {
        return geen_toegang();
    }
    let dagen = dashboard_query(&params);
    let resultaat = app
        .db
        .lock()
        .map_err(|_| "database niet beschikbaar".to_string())
        .and_then(|conn| db::dashboard(&conn, dagen));
    match resultaat {
        Ok(data) => {
            let mut antwoord = Json(data).into_response();
            antwoord.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            antwoord
        }
        Err(e) => {
            tracing::warn!("dashboard-query mislukt: {e}");
            fout(StatusCode::INTERNAL_SERVER_ERROR, "dashboard niet beschikbaar")
        }
    }
}

async fn api_bezoeker(
    State(app): State<App>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if !ingelogd(&app, &headers) {
        return geen_toegang();
    }
    let Some(id) = params.get("id") else {
        return fout(StatusCode::BAD_REQUEST, "id ontbreekt");
    };
    let resultaat = app
        .db
        .lock()
        .map_err(|_| "database niet beschikbaar".to_string())
        .and_then(|conn| db::bezoeker_detail(&conn, id));
    match resultaat {
        Ok(Some(data)) => {
            let mut antwoord = Json(data).into_response();
            antwoord.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            antwoord
        }
        Ok(None) => fout(StatusCode::NOT_FOUND, "bezoeker niet gevonden"),
        Err(e) => {
            tracing::warn!("bezoeker-query mislukt: {e}");
            fout(StatusCode::INTERNAL_SERVER_ERROR, "bezoeker niet beschikbaar")
        }
    }
}

async fn api_export(
    State(app): State<App>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if !ingelogd(&app, &headers) {
        return geen_toegang();
    }
    let dagen = dashboard_query(&params);
    let resultaat = app
        .db
        .lock()
        .map_err(|_| "database niet beschikbaar".to_string())
        .and_then(|conn| db::bezoekers_csv(&conn, dagen));
    match resultaat {
        Ok(csv) => {
            let datum = lokaal_datum(nu_ms(), "%Y-%m-%d");
            let mut antwoord = (StatusCode::OK, csv).into_response();
            let h = antwoord.headers_mut();
            h.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/csv; charset=utf-8"));
            if let Ok(cd) = HeaderValue::from_str(&format!("attachment; filename=\"hendriks-pm-bezoekers-{datum}.csv\"")) {
                h.insert(header::CONTENT_DISPOSITION, cd);
            }
            beveilig_headers(antwoord)
        }
        Err(e) => {
            tracing::warn!("csv-export mislukt: {e}");
            fout(StatusCode::INTERNAL_SERVER_ERROR, "export niet beschikbaar")
        }
    }
}

const CSP: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

fn serveer_bestand(app: &App, bestand: &str) -> Response {
    let inhoud = match fs::read(app.cfg.web.join(bestand)) {
        Ok(i) => i,
        Err(_) => return (StatusCode::NOT_FOUND, "Niet gevonden\n").into_response(),
    };
    let content_type = match bestand {
        "index.html" | "login.html" => "text/html; charset=utf-8",
        "inzicht.css" => "text/css; charset=utf-8",
        "inzicht.js" | "login.js" => "text/javascript; charset=utf-8",
        _ => "application/octet-stream",
    };
    let mut antwoord = (StatusCode::OK, inhoud).into_response();
    let h = antwoord.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP));
    beveilig_headers(antwoord)
}

fn serveer_pagina(app: &App, headers: &HeaderMap) -> Response {
    if ingelogd(app, headers) {
        serveer_bestand(app, "index.html")
    } else {
        serveer_bestand(app, "login.html")
    }
}

async fn inzicht_index(State(app): State<App>, headers: HeaderMap) -> Response {
    serveer_pagina(&app, &headers)
}

async fn inzicht_bestand(State(app): State<App>, headers: HeaderMap, Path(pad): Path<String>) -> Response {
    match pad.as_str() {
        "index.html" => serveer_pagina(&app, &headers),
        // Statische hulpmiddelen mogen zonder login (bevatten geen gegevens); de loginpagina heeft ze nodig.
        "inzicht.css" | "inzicht.js" | "login.js" => serveer_bestand(&app, &pad),
        _ => (StatusCode::NOT_FOUND, "Niet gevonden\n").into_response(),
    }
}

fn router(app: App) -> Router {
    Router::new()
        .route("/inzicht", get(inzicht_index))
        .route("/inzicht/", get(inzicht_index))
        .route("/inzicht/{*pad}", get(inzicht_bestand))
        .route("/api/analyse/bezoek", post(bezoek))
        .route("/api/analyse/verblijf", post(verblijf))
        .route("/api/analyse/klik", post(klik))
        .route("/api/analyse/inloggen", post(api_inloggen))
        .route("/api/analyse/uitloggen", post(api_uitloggen))
        .route("/api/analyse/dashboard", get(api_dashboard))
        .route("/api/analyse/bezoeker", get(api_bezoeker))
        .route("/api/analyse/export.csv", get(api_export))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .with_state(app)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let cfg = Config::uit_omgeving();
    if cfg.wachtwoord.is_empty() {
        tracing::warn!("INZICHT_WACHTWOORD ontbreekt: het dashboard blijft dicht totdat dit geheim is ingesteld");
    }
    let geo = GeoIp::laad(cfg.dbip_city.as_deref(), cfg.dbip_asn.as_deref());
    tracing::info!("DB-IP databases: {:?}", geo.paden());
    let conn = match db::open(&cfg.db) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("database {} openen mislukt: {e}", cfg.db.display());
            std::process::exit(1);
        }
    };
    if let Err(e) = db::ruim_op(&conn, cfg.bewaar_dagen) {
        tracing::warn!("opruimen oude statistieken mislukt: {e}");
    }
    let app = App {
        cfg: Arc::new(cfg),
        db: Arc::new(Mutex::new(conn)),
        geo: Arc::new(geo),
        limiter: Arc::new(Mutex::new(RateLimiter::nieuw())),
    };
    let listen = app.cfg.listen.clone();
    let listener = match tokio::net::TcpListener::bind(&listen).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("luisteren op {listen} mislukt: {e}");
            std::process::exit(1);
        }
    };
    tracing::info!("hendriks.pm inzicht luistert op {listen}");
    if let Err(e) = axum::serve(listener, router(app)).await {
        eprintln!("server gestopt: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request;
    use tower::ServiceExt;

    fn test_app() -> App {
        let tmp = std::env::temp_dir().join(format!("inzicht-test-{}.sqlite", uuid::Uuid::new_v4()));
        let conn = db::open(&tmp).unwrap();
        let cfg = Config {
            listen: "127.0.0.1:0".into(),
            db: tmp,
            web: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../web/inzicht"),
            gebruiker: "patrick".into(),
            wachtwoord: "geheim".into(),
            origins: vec!["hendriks.pm".into(), "localhost".into()],
            dbip_city: None,
            dbip_asn: None,
            bewaar_dagen: 730,
            cookie_secure: false,
        };
        App {
            cfg: Arc::new(cfg),
            db: Arc::new(Mutex::new(conn)),
            geo: Arc::new(GeoIp::laad(None, None)),
            limiter: Arc::new(Mutex::new(RateLimiter::nieuw())),
        }
    }

    #[tokio::test]
    async fn dashboard_vraagt_login() {
        let app = test_app();
        let router = router(app);
        let antwoord = router
            .clone()
            .oneshot(Request::builder().uri("/api/analyse/dashboard").body(axum::body::Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(antwoord.status(), StatusCode::UNAUTHORIZED);
        // Geen native browserpopup: het dashboard heeft een eigen loginpagina.
        assert!(!antwoord.headers().contains_key(header::WWW_AUTHENTICATE));

        let loginpagina = router
            .oneshot(Request::builder().uri("/inzicht/").body(axum::body::Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(loginpagina.status(), StatusCode::OK);
        let body = axum::body::to_bytes(loginpagina.into_body(), 1024 * 1024).await.unwrap();
        let html = String::from_utf8_lossy(&body);
        assert!(html.contains("login-form"));
        assert!(!html.contains("id=\"kpis\""));
    }

    #[tokio::test]
    async fn login_met_sessiecookie() {
        let app = test_app();
        let router = router(app);

        let fout = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/analyse/inloggen")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(r#"{"gebruiker":"patrick","wachtwoord":"verkeerd"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(fout.status(), StatusCode::UNAUTHORIZED);

        let login = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/analyse/inloggen")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(r#"{"gebruiker":"patrick","wachtwoord":"geheim"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::OK);
        let cookie = login
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        assert!(cookie.starts_with("hp_inzicht="));

        let dashboard = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/inzicht/")
                    .header("cookie", &cookie)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(dashboard.status(), StatusCode::OK);
        let body = axum::body::to_bytes(dashboard.into_body(), 1024 * 1024).await.unwrap();
        assert!(String::from_utf8_lossy(&body).contains("id=\"kpis\""));

        let api = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/analyse/dashboard?dagen=7")
                    .header("cookie", &cookie)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(api.status(), StatusCode::OK);

        let uitloggen = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/analyse/uitloggen")
                    .header("cookie", &cookie)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(uitloggen.status(), StatusCode::NO_CONTENT);
        assert!(uitloggen.headers().get(header::SET_COOKIE).is_some());

        let na = router
            .oneshot(
                Request::builder()
                    .uri("/api/analyse/dashboard")
                    .header("cookie", &cookie)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(na.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn dashboard_met_login_en_bezoek() {
        let app = test_app();
        let router = router(app);
        let body = r#"{"pad":"/cv/","titel":"Cv","verwijzer":"https://www.linkedin.com/"}"#;
        let antwoord = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/analyse/bezoek")
                    .header("content-type", "application/json")
                    .header("user-agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
                    .header("x-forwarded-for", "8.8.8.8")
                    .body(axum::body::Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(antwoord.status(), StatusCode::OK);

        let auth = format!("Basic {}", STANDARD.encode("patrick:geheim"));
        let antwoord = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/analyse/dashboard?dagen=7")
                    .header("authorization", auth)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(antwoord.status(), StatusCode::OK);

        let pagina = router
            .oneshot(
                Request::builder()
                    .uri("/inzicht/")
                    .header("authorization", format!("Basic {}", STANDARD.encode("patrick:geheim")))
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(pagina.status(), StatusCode::OK);
    }
}
