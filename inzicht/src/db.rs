//! SQLite-opslag, verwerking van bezoekersevents en de queries achter het dashboard.

use chrono::{Datelike, Duration, NaiveDate, TimeZone, Timelike, Utc};
use chrono_tz::Europe::Amsterdam;
use rusqlite::{Connection, OptionalExtension, named_params, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::path::Path;
use uuid::Uuid;

use crate::geo::GeoIp;
use crate::ua::{is_bot, parse_ua};
use crate::util::{
    bron_bepalen, geldige_id, host_van_url, is_eigen_host, lokaal_datum, normaliseer_pad, nu_ms, schoon,
};

const SESSIE_GAT_MS: i64 = 30 * 60 * 1000;
const MAX_VERBLIJF_MS: i64 = 30 * 60 * 1000;

#[derive(Debug, Default, Deserialize)]
pub struct BezoekIn {
    #[serde(default)]
    pub bezoeker: String,
    #[serde(default)]
    pub pad: String,
    #[serde(default)]
    pub titel: String,
    #[serde(default)]
    pub verwijzer: String,
    #[serde(default)]
    pub taal: String,
    #[serde(default)]
    pub scherm: String,
    #[serde(default)]
    pub utm_bron: String,
    #[serde(default)]
    pub utm_medium: String,
    #[serde(default)]
    pub utm_campagne: String,
}

#[derive(Debug, Serialize)]
pub struct BezoekUit {
    pub bezoeker: String,
    pub sessie: String,
    pub weergave: String,
}

pub struct VerwerkContext<'a> {
    pub ua: &'a str,
    pub ip: Option<IpAddr>,
    pub geo: &'a GeoIp,
}

pub fn open(pad: &Path) -> rusqlite::Result<Connection> {
    if let Some(map) = pad.parent() {
        let _ = std::fs::create_dir_all(map);
    }
    let conn = Connection::open(pad)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "busy_timeout", 5000)?;
    conn.execute_batch(include_str!("schema.sql"))?;
    Ok(conn)
}

/// Bewaartermijn: verwijder oude paginaweergaven en daarna lege sessies/bezoekers.
pub fn ruim_op(conn: &Connection, bewaar_dagen: i64) -> rusqlite::Result<()> {
    if bewaar_dagen <= 0 {
        return Ok(());
    }
    let grens = nu_ms() - bewaar_dagen * 86_400_000;
    conn.execute("DELETE FROM paginaweergaven WHERE tijd < ?1", params![grens])?;
    conn.execute(
        "DELETE FROM klikken WHERE tijd < ?1",
        params![grens],
    )?;
    conn.execute(
        "DELETE FROM sessies WHERE NOT EXISTS (SELECT 1 FROM paginaweergaven p WHERE p.sessie_id = sessies.id)",
        [],
    )?;
    conn.execute(
        "DELETE FROM bezoekers WHERE NOT EXISTS (SELECT 1 FROM sessies s WHERE s.bezoeker_id = bezoekers.id)",
        [],
    )?;
    conn.execute("PRAGMA optimize", [])?;
    Ok(())
}

fn schone_verwijzer(ruw: &str) -> String {
    let ruw = schoon(ruw, 500);
    if !(ruw.starts_with("https://") || ruw.starts_with("http://")) {
        return String::new();
    }
    if host_van_url(&ruw).map(|h| is_eigen_host(&h)).unwrap_or(false) {
        return String::new();
    }
    ruw
}

/// Verwerkt één paginaweergave. Geeft `None` terug als het verzoek genegeerd wordt
/// (bot, verkeerd pad of ontbrekende User-Agent).
pub fn verwerk_bezoek(
    conn: &mut Connection,
    invoer: &BezoekIn,
    ctx: &VerwerkContext<'_>,
) -> Result<Option<BezoekUit>, String> {
    if ctx.ua.trim().is_empty() || is_bot(ctx.ua) {
        return Ok(None);
    }
    let Some(pad) = normaliseer_pad(&invoer.pad) else {
        return Ok(None);
    };
    let nu = nu_ms();
    let bezoeker_id = if geldige_id(&invoer.bezoeker) {
        invoer.bezoeker.clone()
    } else {
        Uuid::new_v4().to_string()
    };
    let verwijzer = schone_verwijzer(&invoer.verwijzer);
    let titel = schoon(&invoer.titel, 160);
    let taal = schoon(&invoer.taal, 20);
    let scherm = schoon(&invoer.scherm, 20);

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let bestaat: Option<String> = tx
        .query_row("SELECT id FROM bezoekers WHERE id = ?1", params![bezoeker_id], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    let nieuwe_bezoeker = bestaat.is_none();

    let laatste_sessie: Option<(String, i64)> = tx
        .query_row(
            "SELECT id, eind FROM sessies WHERE bezoeker_id = ?1 ORDER BY start DESC LIMIT 1",
            params![bezoeker_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let hergebruik = match &laatste_sessie {
        // Kleine klokverschillen of een eerder gemelde verblijfsduur kunnen `eind` iets na `nu` zetten.
        Some((id, eind)) if nu - *eind <= SESSIE_GAT_MS => Some(id.clone()),
        _ => None,
    };
    let nieuwe_sessie = hergebruik.is_none();

    let ua_info = parse_ua(ctx.ua);
    let geo = if nieuwe_bezoeker || nieuwe_sessie {
        ctx.ip.map(|ip| ctx.geo.zoek(ip)).unwrap_or_default()
    } else {
        Default::default()
    };

    if nieuwe_bezoeker {
        tx.execute(
            "INSERT INTO bezoekers (id, eerste_keer, laatste_keer, browser, browser_versie, os, os_versie,
                toestel, toestel_type, taal, scherm, land_code, land, regio, stad, latitude, longitude,
                tijdzone, asn, organisatie, ip_versie)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
            params![
                bezoeker_id,
                nu,
                nu,
                ua_info.browser,
                ua_info.browser_versie,
                ua_info.os,
                ua_info.os_versie,
                ua_info.toestel,
                ua_info.toestel_type,
                taal,
                scherm,
                geo.land_code,
                geo.land,
                geo.regio,
                geo.stad,
                geo.latitude,
                geo.longitude,
                geo.tijdzone,
                geo.asn,
                geo.organisatie,
                geo.ip_versie,
            ],
        )
        .map_err(|e| e.to_string())?;
    } else if nieuwe_sessie {
        tx.execute(
            "UPDATE bezoekers SET laatste_keer = ?1, browser = ?2, browser_versie = ?3, os = ?4, os_versie = ?5,
                toestel = ?6, toestel_type = ?7, taal = ?8, scherm = ?9, land_code = ?10, land = ?11,
                regio = ?12, stad = ?13, latitude = ?14, longitude = ?15, tijdzone = ?16, asn = ?17,
                organisatie = ?18, ip_versie = ?19 WHERE id = ?20",
            params![
                nu,
                ua_info.browser,
                ua_info.browser_versie,
                ua_info.os,
                ua_info.os_versie,
                ua_info.toestel,
                ua_info.toestel_type,
                taal,
                scherm,
                geo.land_code,
                geo.land,
                geo.regio,
                geo.stad,
                geo.latitude,
                geo.longitude,
                geo.tijdzone,
                geo.asn,
                geo.organisatie,
                geo.ip_versie,
                bezoeker_id,
            ],
        )
        .map_err(|e| e.to_string())?;
    } else {
        tx.execute("UPDATE bezoekers SET laatste_keer = ?1 WHERE id = ?2", params![nu, bezoeker_id])
            .map_err(|e| e.to_string())?;
    }

    let (sessie_id, sessie_bron) = if let Some(id) = hergebruik {
        tx.execute(
            "UPDATE sessies SET eind = MAX(eind, ?1), paginaweergaven = paginaweergaven + 1,
                uitgangspagina = ?2 WHERE id = ?3",
            params![nu, pad, id],
        )
        .map_err(|e| e.to_string())?;
        (id, String::new())
    } else {
        let (mut bron, campagne) = bron_bepalen(
            &verwijzer,
            &invoer.utm_bron,
            &invoer.utm_medium,
            &invoer.utm_campagne,
        );
        if bron == "Intern" {
            bron = "Direct".into();
        }
        let id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO sessies (id, bezoeker_id, start, eind, paginaweergaven, bron, verwijzer, campagne,
                landplaats, uitgangspagina) VALUES (?1, ?2, ?3, ?3, 1, ?4, ?5, ?6, ?7, ?7)",
            params![id, bezoeker_id, nu, bron, verwijzer, campagne, pad],
        )
        .map_err(|e| e.to_string())?;
        (id, bron)
    };

    let weergave_id = Uuid::new_v4().to_string();
    let pagina_bron = if nieuwe_sessie { sessie_bron.as_str() } else { "" };
    tx.execute(
        "INSERT INTO paginaweergaven (id, sessie_id, bezoeker_id, tijd, pad, titel, verwijzer, bron, duur_ms,
            scroll_pct, inkomst) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, 0, ?9)",
        params![
            weergave_id,
            sessie_id,
            bezoeker_id,
            nu,
            pad,
            titel,
            verwijzer,
            pagina_bron,
            if nieuwe_sessie { 1 } else { 0 }
        ],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;

    Ok(Some(BezoekUit { bezoeker: bezoeker_id, sessie: sessie_id, weergave: weergave_id }))
}

pub fn verwerk_verblijf(conn: &Connection, bezoeker: &str, weergave: &str, duur: i64, scroll: i64) -> Result<(), String> {
    if !geldige_id(bezoeker) || !geldige_id(weergave) {
        return Ok(());
    }
    let duur = duur.clamp(0, MAX_VERBLIJF_MS);
    let scroll = scroll.clamp(0, 100);
    let gewijzigd = conn
        .execute(
            "UPDATE paginaweergaven SET duur_ms = MAX(duur_ms, ?1), scroll_pct = MAX(scroll_pct, ?2)
             WHERE id = ?3 AND bezoeker_id = ?4",
            params![duur, scroll, weergave, bezoeker],
        )
        .map_err(|e| e.to_string())?;
    if gewijzigd > 0 {
        if let Ok((sessie_id, tijd, duur_ms)) = conn.query_row(
            "SELECT sessie_id, tijd, duur_ms FROM paginaweergaven WHERE id = ?1",
            params![weergave],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)),
        ) {
            let eind = (tijd + duur_ms).min(nu_ms() + 1000).max(tijd);
            conn.execute("UPDATE sessies SET eind = MAX(eind, ?1) WHERE id = ?2", params![eind, sessie_id])
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn verwerk_klik(conn: &Connection, bezoeker: &str, pad: &str, doel: &str, soort: &str) -> Result<(), String> {
    if !geldige_id(bezoeker) {
        return Ok(());
    }
    let Some(pad) = normaliseer_pad(pad) else {
        return Ok(());
    };
    let doel = schoon(doel, 400);
    let geldig_doel = doel.starts_with("https://") || doel.starts_with("http://") || doel.starts_with("mailto:");
    if !geldig_doel {
        return Ok(());
    }
    let soort = match soort {
        "download" => "download",
        "mail" => "mail",
        _ => {
            if doel.starts_with("mailto:") {
                "mail"
            } else {
                "extern"
            }
        }
    };
    let nu = nu_ms();
    let sessie: Option<String> = conn
        .query_row(
            "SELECT id FROM sessies WHERE bezoeker_id = ?1 AND (?2 - eind) <= ?3 ORDER BY start DESC LIMIT 1",
            params![bezoeker, nu, SESSIE_GAT_MS],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(sessie_id) = sessie {
        conn.execute(
            "INSERT INTO klikken (sessie_id, bezoeker_id, tijd, pad, doel, soort) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![sessie_id, bezoeker, nu, pad, doel, soort],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ───────────────────────── beheerderssessies ─────────────────────────

pub fn maak_beheer_sessie(conn: &Connection, token: &str, verloopt: i64) -> Result<(), String> {
    conn.execute("DELETE FROM beheer_sessies WHERE verloopt <= ?1", params![nu_ms()])
        .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO beheer_sessies (token, verloopt) VALUES (?1, ?2)",
        params![token, verloopt],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn beheer_sessie_geldig(conn: &Connection, token: &str, nu: i64) -> bool {
    conn.query_row(
        "SELECT 1 FROM beheer_sessies WHERE token = ?1 AND verloopt > ?2",
        params![token, nu],
        |_| Ok(()),
    )
    .optional()
    .ok()
    .flatten()
    .is_some()
}

pub fn verwijder_beheer_sessie(conn: &Connection, token: &str) -> Result<(), String> {
    conn.execute("DELETE FROM beheer_sessies WHERE token = ?1", params![token])
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ───────────────────────── dashboard ─────────────────────────

pub fn parse_dagen(s: Option<&str>) -> i64 {
    match s.and_then(|v| v.parse::<i64>().ok()).unwrap_or(30) {
        0 | 1 | 7 | 30 | 90 | 365 => s.and_then(|v| v.parse::<i64>().ok()).unwrap_or(30),
        _ => 30,
    }
}

fn middernacht_ms(datum: NaiveDate) -> i64 {
    Amsterdam
        .from_local_datetime(&datum.and_hms_opt(0, 0, 0).expect("middernacht"))
        .earliest()
        .map(|d| d.timestamp_millis())
        .unwrap_or(0)
}

fn lokale_datum(ms: i64) -> NaiveDate {
    Amsterdam
        .timestamp_millis_opt(ms)
        .single()
        .map(|d| d.date_naive())
        .unwrap_or_else(|| Utc.timestamp_millis_opt(ms).single().map(|d| d.date_naive()).unwrap_or_default())
}

const MAANDEN_KORT: [&str; 12] = ["jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec"];
const DAGEN_KORT: [&str; 7] = ["ma", "di", "wo", "do", "vr", "za", "zo"];

fn dag_label(datum: NaiveDate, met_jaar: bool) -> String {
    let basis = format!("{} {}", datum.day(), MAANDEN_KORT[datum.month0() as usize]);
    if met_jaar { format!("{basis} {}", datum.year()) } else { basis }
}

fn volledig_dag_label(datum: NaiveDate) -> String {
    format!(
        "{} {} {}",
        DAGEN_KORT[datum.weekday().num_days_from_monday() as usize],
        dag_label(datum, true),
        ""
    )
    .trim()
    .to_string()
}

struct Bucket {
    label: String,
    volledig: String,
    bezoekers: HashSet<String>,
    sessies: i64,
    weergaven: i64,
}

struct Periode {
    nu: i64,
    van: i64,
    vorig: Option<(i64, i64)>,
    eenheid: &'static str,
    buckets: Vec<(String, Bucket)>,
}

fn maak_periode(conn: &Connection, dagen: i64) -> Result<Periode, String> {
    let nu = nu_ms();
    let vandaag = lokale_datum(nu);
    let mut buckets: Vec<(String, Bucket)> = Vec::new();
    let (van, vorig, eenheid);

    if dagen == 1 {
        let nu_lokaal = Amsterdam.timestamp_millis_opt(nu).single().ok_or("tijd")?;
        let huidig_uur = nu_lokaal
            .with_minute(0)
            .and_then(|d| d.with_second(0))
            .and_then(|d| d.with_nanosecond(0))
            .ok_or("uur")?;
        let start = huidig_uur - Duration::hours(23);
        let start_ms = start.timestamp_millis();
        for i in 0..24 {
            let d = start + Duration::hours(i);
            let sleutel = d.format("%Y-%m-%d %H").to_string();
            let label = d.format("%H:00").to_string();
            buckets.push((
                sleutel,
                Bucket {
                    label,
                    volledig: format!(
                        "{} {}",
                        DAGEN_KORT[d.weekday().num_days_from_monday() as usize],
                        format!("{} {}", dag_label(d.date_naive(), false), d.format("%H:00"))
                    ),
                    bezoekers: HashSet::new(),
                    sessies: 0,
                    weergaven: 0,
                },
            ));
        }
        van = start_ms;
        vorig = Some((start_ms - 86_400_000, start_ms - 1));
        eenheid = "uur";
    } else if dagen == 0 {
        let vroegste: Option<i64> = conn
            .query_row("SELECT MIN(tijd) FROM paginaweergaven", [], |r| r.get(0))
            .optional()
            .map_err(|e| e.to_string())?
            .flatten();
        let mut start_datum = vroegste.map(lokale_datum).unwrap_or(vandaag);
        let oudste_toegestaan = vandaag - Duration::days(729);
        if start_datum < oudste_toegestaan {
            start_datum = oudste_toegestaan;
        }
        let mut d = start_datum;
        while d <= vandaag {
            buckets.push((
                d.format("%Y-%m-%d").to_string(),
                Bucket {
                    label: dag_label(d, false),
                    volledig: volledig_dag_label(d),
                    bezoekers: HashSet::new(),
                    sessies: 0,
                    weergaven: 0,
                },
            ));
            d += Duration::days(1);
        }
        van = 0;
        vorig = None;
        eenheid = "dag";
    } else {
        let start_datum = vandaag - Duration::days(dagen - 1);
        for i in 0..dagen {
            let d = start_datum + Duration::days(i);
            buckets.push((
                d.format("%Y-%m-%d").to_string(),
                Bucket {
                    label: dag_label(d, false),
                    volledig: volledig_dag_label(d),
                    bezoekers: HashSet::new(),
                    sessies: 0,
                    weergaven: 0,
                },
            ));
        }
        van = middernacht_ms(start_datum);
        let duur = (nu - van).max(1);
        vorig = Some(((van - duur).max(0), van - 1));
        eenheid = "dag";
    }

    Ok(Periode { nu, van, vorig, eenheid, buckets })
}

fn bucket_sleutel(ts: i64, eenheid: &str) -> String {
    if eenheid == "uur" {
        lokaal_datum(ts, "%Y-%m-%d %H")
    } else {
        lokaal_datum(ts, "%Y-%m-%d")
    }
}

fn vul_reeks(conn: &Connection, periode: &mut Periode) -> Result<(), String> {
    let mut index: HashMap<String, usize> = periode
        .buckets
        .iter()
        .enumerate()
        .map(|(i, (k, _))| (k.clone(), i))
        .collect();
    {
        let mut stmt = conn
            .prepare("SELECT tijd, bezoeker_id FROM paginaweergaven WHERE tijd >= ?1 AND tijd <= ?2")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![periode.van, periode.nu], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (tijd, bezoeker) = row.map_err(|e| e.to_string())?;
            let sleutel = bucket_sleutel(tijd, periode.eenheid);
            if let Some(&i) = index.get(&sleutel) {
                let b = &mut periode.buckets[i].1;
                b.bezoekers.insert(bezoeker);
                b.weergaven += 1;
            }
        }
    }
    {
        let mut stmt = conn
            .prepare("SELECT start FROM sessies WHERE start >= ?1 AND start <= ?2")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![periode.van, periode.nu], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?;
        for row in rows {
            let start = row.map_err(|e| e.to_string())?;
            let sleutel = bucket_sleutel(start, periode.eenheid);
            if let Some(&i) = index.get(&sleutel) {
                periode.buckets[i].1.sessies += 1;
            }
        }
    }
    index.clear();
    Ok(())
}

struct Kern {
    bezoekers: i64,
    sessies: i64,
    paginaweergaven: i64,
    klikken: i64,
    gem_duur_ms: i64,
    bounce_pct: f64,
}

fn kern_totalen(conn: &Connection, van: i64, nu: i64) -> Result<Kern, String> {
    let bezoekers = conn
        .query_row(
            "SELECT COUNT(DISTINCT bezoeker_id) FROM paginaweergaven WHERE tijd >= ?1 AND tijd <= ?2",
            params![van, nu],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let sessies = conn
        .query_row(
            "SELECT COUNT(*) FROM sessies WHERE start >= ?1 AND start <= ?2",
            params![van, nu],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let paginaweergaven = conn
        .query_row(
            "SELECT COUNT(*) FROM paginaweergaven WHERE tijd >= ?1 AND tijd <= ?2",
            params![van, nu],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let klikken = conn
        .query_row(
            "SELECT COUNT(*) FROM klikken WHERE tijd >= ?1 AND tijd <= ?2",
            params![van, nu],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let (gem_duur, bounce): (f64, f64) = conn
        .query_row(
            "SELECT COALESCE(AVG(eind - start), 0),
                COALESCE(100.0 * SUM(CASE WHEN paginaweergaven <= 1 THEN 1 ELSE 0 END) / NULLIF(COUNT(*), 0), 0)
             FROM sessies WHERE start >= ?1 AND start <= ?2",
            params![van, nu],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    Ok(Kern {
        bezoekers,
        sessies,
        paginaweergaven,
        klikken,
        gem_duur_ms: gem_duur.round() as i64,
        bounce_pct: (bounce * 10.0).round() / 10.0,
    })
}

fn wie_rows(conn: &Connection, van: i64, nu: i64, limiet: i64) -> Result<Vec<Value>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT v.id, v.eerste_keer, v.laatste_keer,
                v.land_code, v.land, v.regio, v.stad, v.organisatie, v.asn,
                v.browser, v.browser_versie, v.os, v.os_versie, v.toestel, v.toestel_type, v.taal, v.scherm,
                (SELECT MIN(p.tijd) FROM paginaweergaven p WHERE p.bezoeker_id = v.id AND p.tijd BETWEEN :van AND :nu) AS eerste_in_periode,
                (SELECT MAX(p.tijd) FROM paginaweergaven p WHERE p.bezoeker_id = v.id AND p.tijd BETWEEN :van AND :nu) AS laatste_in_periode,
                (SELECT COUNT(*) FROM paginaweergaven p WHERE p.bezoeker_id = v.id AND p.tijd BETWEEN :van AND :nu) AS weergaven,
                (SELECT COUNT(*) FROM sessies s WHERE s.bezoeker_id = v.id AND s.start BETWEEN :van AND :nu) AS sessies,
                (SELECT COUNT(*) FROM sessies s WHERE s.bezoeker_id = v.id) AS sessies_totaal,
                (SELECT COUNT(*) FROM klikken k WHERE k.bezoeker_id = v.id AND k.tijd BETWEEN :van AND :nu) AS klikken,
                COALESCE((SELECT bron FROM sessies s WHERE s.bezoeker_id = v.id ORDER BY s.start ASC LIMIT 1), '') AS bron,
                COALESCE((SELECT verwijzer FROM sessies s WHERE s.bezoeker_id = v.id ORDER BY s.start ASC LIMIT 1), '') AS verwijzer,
                COALESCE((SELECT campagne FROM sessies s WHERE s.bezoeker_id = v.id ORDER BY s.start ASC LIMIT 1), '') AS campagne,
                COALESCE((SELECT bron FROM sessies s WHERE s.bezoeker_id = v.id ORDER BY s.start DESC LIMIT 1), '') AS laatste_bron
             FROM bezoekers v
             WHERE EXISTS (
                SELECT 1 FROM paginaweergaven p WHERE p.bezoeker_id = v.id AND p.tijd BETWEEN :van AND :nu
             )
             ORDER BY laatste_in_periode DESC
             LIMIT :limiet",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(
            named_params! { ":van": van, ":nu": nu, ":limiet": limiet },
            |r| {
                let eerste_keer: i64 = r.get(1)?;
                let eerste_in_periode: Option<i64> = r.get(17)?;
                let laatste_in_periode: Option<i64> = r.get(18)?;
                Ok(json!({
                    "id": r.get::<_, String>(0)?,
                    "eerste_keer": eerste_keer,
                    "laatste_keer": r.get::<_, i64>(2)?,
                    "eerste_in_periode": eerste_in_periode.unwrap_or(eerste_keer),
                    "laatste_in_periode": laatste_in_periode.unwrap_or(eerste_keer),
                    "land_code": r.get::<_, String>(3)?,
                    "land": r.get::<_, String>(4)?,
                    "regio": r.get::<_, String>(5)?,
                    "stad": r.get::<_, String>(6)?,
                    "organisatie": r.get::<_, String>(7)?,
                    "asn": r.get::<_, String>(8)?,
                    "browser": r.get::<_, String>(9)?,
                    "browser_versie": r.get::<_, String>(10)?,
                    "os": r.get::<_, String>(11)?,
                    "os_versie": r.get::<_, String>(12)?,
                    "toestel": r.get::<_, String>(13)?,
                    "toestel_type": r.get::<_, String>(14)?,
                    "taal": r.get::<_, String>(15)?,
                    "scherm": r.get::<_, String>(16)?,
                    "weergaven": r.get::<_, i64>(19)?,
                    "sessies": r.get::<_, i64>(20)?,
                    "sessies_totaal": r.get::<_, i64>(21)?,
                    "klikken": r.get::<_, i64>(22)?,
                    "bron": r.get::<_, String>(23)?,
                    "verwijzer": r.get::<_, String>(24)?,
                    "campagne": r.get::<_, String>(25)?,
                    "laatste_bron": r.get::<_, String>(26)?,
                    "terugkerend": eerste_keer < van,
                }))
            },
        )
        .map_err(|e| e.to_string())?;
    let mut uit = Vec::new();
    for row in rows {
        uit.push(row.map_err(|e| e.to_string())?);
    }
    Ok(uit)
}

fn gegroepeerde_waar(
    conn: &Connection,
    van: i64,
    nu: i64,
    kolommen: &str,
    namen: &[&str],
    groep: &str,
    order: &str,
) -> Result<Vec<Value>, String> {
    let sql = format!(
        "WITH actief AS (
            SELECT bezoeker_id, COUNT(*) AS weergaven FROM paginaweergaven
            WHERE tijd BETWEEN :van AND :nu GROUP BY bezoeker_id
         ),
         sess AS (
            SELECT bezoeker_id, COUNT(*) AS sessies FROM sessies
            WHERE start BETWEEN :van AND :nu GROUP BY bezoeker_id
         )
         SELECT {kolommen}, COUNT(*) AS bezoekers, COALESCE(SUM(sess.sessies), 0) AS sessies
         FROM actief a
         JOIN bezoekers v ON v.id = a.bezoeker_id
         LEFT JOIN sess ON sess.bezoeker_id = v.id
         GROUP BY {groep}
         ORDER BY {order}
         LIMIT 50"
    );
    let aantal = namen.len();
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(named_params! { ":van": van, ":nu": nu }, |r| {
            let mut obj = serde_json::Map::new();
            for (i, naam) in namen.iter().enumerate() {
                obj.insert((*naam).to_string(), json!(r.get::<_, String>(i)?));
            }
            obj.insert("bezoekers".into(), json!(r.get::<_, i64>(aantal)?));
            obj.insert("sessies".into(), json!(r.get::<_, i64>(aantal + 1)?));
            Ok(Value::Object(obj))
        })
        .map_err(|e| e.to_string())?;
    let mut uit = Vec::new();
    for row in rows {
        uit.push(row.map_err(|e| e.to_string())?);
    }
    Ok(uit)
}

fn groep_naam(conn: &Connection, van: i64, nu: i64, expressie: &str) -> Result<Vec<Value>, String> {
    let sql = format!(
        "SELECT COALESCE(NULLIF({expressie}, ''), 'Onbekend') AS naam,
                COUNT(*) AS sessies, COUNT(DISTINCT s.bezoeker_id) AS bezoekers
         FROM sessies s JOIN bezoekers v ON v.id = s.bezoeker_id
         WHERE s.start BETWEEN :van AND :nu
         GROUP BY 1 ORDER BY sessies DESC, naam ASC LIMIT 30"
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(named_params! { ":van": van, ":nu": nu }, |r| {
            Ok(json!({
                "naam": r.get::<_, String>(0)?,
                "sessies": r.get::<_, i64>(1)?,
                "bezoekers": r.get::<_, i64>(2)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    let mut uit = Vec::new();
    for row in rows {
        uit.push(row.map_err(|e| e.to_string())?);
    }
    Ok(uit)
}

pub fn dashboard(conn: &Connection, dagen: i64) -> Result<Value, String> {
    let mut periode = maak_periode(conn, dagen)?;
    vul_reeks(conn, &mut periode)?;
    let Kern { bezoekers, sessies, paginaweergaven, klikken, gem_duur_ms, bounce_pct } =
        kern_totalen(conn, periode.van, periode.nu)?;

    let nieuw: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM bezoekers WHERE eerste_keer >= ?1 AND eerste_keer <= ?2",
            params![periode.van, periode.nu],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let terugkerend = (bezoekers - nieuw).max(0);

    let vorige = match periode.vorig {
        Some((pvan, pnu)) => {
            let k = kern_totalen(conn, pvan, pnu)?;
            Some(json!({
                "bezoekers": k.bezoekers,
                "sessies": k.sessies,
                "paginaweergaven": k.paginaweergaven,
                "klikken": k.klikken,
                "gem_sessieduur_ms": k.gem_duur_ms,
                "bounce_pct": k.bounce_pct,
            }))
        }
        None => None,
    };

    let reeks: Vec<Value> = periode
        .buckets
        .iter()
        .map(|(sleutel, b)| {
            json!({
                "datum": sleutel,
                "label": b.label,
                "volledig": b.volledig,
                "bezoekers": b.bezoekers.len() as i64,
                "sessies": b.sessies,
                "paginaweergaven": b.weergaven,
            })
        })
        .collect();

    let wie = wie_rows(conn, periode.van, periode.nu, 500)?;

    // Waar
    let landen = gegroepeerde_waar(
        conn,
        periode.van,
        periode.nu,
        "COALESCE(NULLIF(v.land_code, ''), '') AS land_code, COALESCE(NULLIF(v.land, ''), 'Onbekend') AS naam",
        &["land_code", "naam"],
        "v.land_code, v.land",
        "bezoekers DESC, sessies DESC",
    )?;
    let steden = gegroepeerde_waar(
        conn,
        periode.van,
        periode.nu,
        "COALESCE(NULLIF(v.land_code, ''), '') AS land_code, COALESCE(NULLIF(v.land, ''), 'Onbekend') AS naam,
         COALESCE(NULLIF(v.regio, ''), '') AS regio, COALESCE(NULLIF(v.stad, ''), 'Onbekend') AS stad",
        &["land_code", "naam", "regio", "stad"],
        "v.land_code, v.land, v.regio, v.stad",
        "bezoekers DESC, sessies DESC",
    )?;
    let organisaties = gegroepeerde_waar(
        conn,
        periode.van,
        periode.nu,
        "'' AS land_code, '' AS naam, '' AS regio, '' AS stad,
         COALESCE(NULLIF(v.asn, ''), '') AS asn, COALESCE(NULLIF(v.organisatie, ''), 'Onbekend') AS organisatie",
        &["land_code", "naam", "regio", "stad", "asn", "organisatie"],
        "v.asn, v.organisatie",
        "bezoekers DESC, sessies DESC",
    )?;

    // Wanneer
    let mut uren = [0i64; 24];
    let mut weekdagen = [0i64; 7];
    let mut heatmap = [[0i64; 24]; 7];
    {
        let mut stmt = conn
            .prepare("SELECT start FROM sessies WHERE start >= ?1 AND start <= ?2")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![periode.van, periode.nu], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?;
        for row in rows {
            let start = row.map_err(|e| e.to_string())?;
            if let Some(dt) = Amsterdam.timestamp_millis_opt(start).single() {
                let uur = dt.hour() as usize;
                let dag = dt.weekday().num_days_from_monday() as usize;
                if uur < 24 && dag < 7 {
                    uren[uur] += 1;
                    weekdagen[dag] += 1;
                    heatmap[dag][uur] += 1;
                }
            }
        }
    }
    let recent: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT p.tijd, p.bezoeker_id, p.sessie_id, p.pad, p.titel, COALESCE(v.stad, ''), COALESCE(v.land_code, ''),
                        COALESCE(v.organisatie, ''), COALESCE(s.bron, ''), COALESCE(v.toestel_type, '')
                 FROM paginaweergaven p
                 JOIN bezoekers v ON v.id = p.bezoeker_id
                 LEFT JOIN sessies s ON s.id = p.sessie_id
                 WHERE p.tijd >= ?1 AND p.tijd <= ?2
                 ORDER BY p.tijd DESC LIMIT 25",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![periode.van, periode.nu], |r| {
                Ok(json!({
                    "tijd": r.get::<_, i64>(0)?,
                    "bezoeker": r.get::<_, String>(1)?,
                    "sessie": r.get::<_, String>(2)?,
                    "pad": r.get::<_, String>(3)?,
                    "titel": r.get::<_, String>(4)?,
                    "stad": r.get::<_, String>(5)?,
                    "land_code": r.get::<_, String>(6)?,
                    "organisatie": r.get::<_, String>(7)?,
                    "bron": r.get::<_, String>(8)?,
                    "toestel_type": r.get::<_, String>(9)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            uit.push(row.map_err(|e| e.to_string())?);
        }
        uit
    };

    // Wat
    let paginas: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT p.pad,
                    COALESCE((SELECT titel FROM paginaweergaven p2 WHERE p2.pad = p.pad
                              AND p2.tijd BETWEEN :van AND :nu ORDER BY p2.tijd DESC LIMIT 1), ''),
                    COUNT(*) AS weergaven, COUNT(DISTINCT p.bezoeker_id) AS bezoekers,
                    COALESCE(AVG(p.duur_ms), 0) AS gem_duur_ms, COALESCE(AVG(p.scroll_pct), 0) AS scroll_gem
                 FROM paginaweergaven p
                 WHERE p.tijd BETWEEN :van AND :nu
                 GROUP BY p.pad ORDER BY weergaven DESC, p.pad ASC LIMIT 50",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(named_params! { ":van": periode.van, ":nu": periode.nu }, |r| {
                Ok(json!({
                    "pad": r.get::<_, String>(0)?,
                    "titel": r.get::<_, String>(1)?,
                    "weergaven": r.get::<_, i64>(2)?,
                    "bezoekers": r.get::<_, i64>(3)?,
                    "gem_duur_ms": r.get::<_, f64>(4)?.round() as i64,
                    "scroll_gem": (r.get::<_, f64>(5)? * 10.0).round() / 10.0,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            uit.push(row.map_err(|e| e.to_string())?);
        }
        uit
    };
    let instappaginas: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT landplaats AS pad, COUNT(*) AS sessies FROM sessies
                 WHERE start BETWEEN :van AND :nu GROUP BY landplaats ORDER BY sessies DESC, pad ASC LIMIT 30",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(named_params! { ":van": periode.van, ":nu": periode.nu }, |r| {
                Ok(json!({ "pad": r.get::<_, String>(0)?, "sessies": r.get::<_, i64>(1)? }))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            uit.push(row.map_err(|e| e.to_string())?);
        }
        uit
    };
    let uitstappaginas: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT uitgangspagina AS pad, COUNT(*) AS sessies FROM sessies
                 WHERE start BETWEEN :van AND :nu GROUP BY uitgangspagina ORDER BY sessies DESC, pad ASC LIMIT 30",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(named_params! { ":van": periode.van, ":nu": periode.nu }, |r| {
                Ok(json!({ "pad": r.get::<_, String>(0)?, "sessies": r.get::<_, i64>(1)? }))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            uit.push(row.map_err(|e| e.to_string())?);
        }
        uit
    };
    let bronnen: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT COALESCE(NULLIF(bron, ''), 'Onbekend') AS naam, COUNT(*) AS sessies,
                        COUNT(DISTINCT bezoeker_id) AS bezoekers
                 FROM sessies WHERE start BETWEEN :van AND :nu GROUP BY 1 ORDER BY sessies DESC, naam ASC LIMIT 30",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(named_params! { ":van": periode.van, ":nu": periode.nu }, |r| {
                Ok(json!({
                    "naam": r.get::<_, String>(0)?,
                    "sessies": r.get::<_, i64>(1)?,
                    "bezoekers": r.get::<_, i64>(2)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            uit.push(row.map_err(|e| e.to_string())?);
        }
        uit
    };
    let verwijzers: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT verwijzer, bezoeker_id FROM sessies
                 WHERE start BETWEEN :van AND :nu AND verwijzer != ''",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(named_params! { ":van": periode.van, ":nu": periode.nu }, |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(|e| e.to_string())?;
        let mut groepen: BTreeMap<String, (i64, HashSet<String>)> = BTreeMap::new();
        for row in rows {
            let (url, bezoeker) = row.map_err(|e| e.to_string())?;
            let Some(host) = host_van_url(&url) else { continue };
            if is_eigen_host(&host) {
                continue;
            }
            let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
            let entry = groepen.entry(host).or_insert((0, HashSet::new()));
            entry.0 += 1;
            entry.1.insert(bezoeker);
        }
        let mut lijst: Vec<(String, i64, usize)> = groepen
            .into_iter()
            .map(|(host, (sessies, bezoekers))| (host, sessies, bezoekers.len()))
            .collect();
        lijst.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        lijst
            .into_iter()
            .take(30)
            .map(|(host, sessies, bezoekers)| json!({ "host": host, "sessies": sessies, "bezoekers": bezoekers }))
            .collect()
    };
    let campagnes: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT campagne, COUNT(*) AS sessies, COUNT(DISTINCT bezoeker_id) AS bezoekers
                 FROM sessies WHERE start BETWEEN :van AND :nu AND campagne != ''
                 GROUP BY campagne ORDER BY sessies DESC, campagne ASC LIMIT 30",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(named_params! { ":van": periode.van, ":nu": periode.nu }, |r| {
                Ok(json!({
                    "campagne": r.get::<_, String>(0)?,
                    "sessies": r.get::<_, i64>(1)?,
                    "bezoekers": r.get::<_, i64>(2)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            uit.push(row.map_err(|e| e.to_string())?);
        }
        uit
    };
    let apparaten = groep_naam(conn, periode.van, periode.nu, "v.toestel_type")?;
    let browsers = groep_naam(conn, periode.van, periode.nu, "v.browser")?;
    let systemen = groep_naam(conn, periode.van, periode.nu, "v.os")?;
    let talen = groep_naam(conn, periode.van, periode.nu, "v.taal")?;
    let klikken_lijst: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT doel, soort, COUNT(*) AS aantal, COUNT(DISTINCT bezoeker_id) AS bezoekers
                 FROM klikken WHERE tijd BETWEEN :van AND :nu
                 GROUP BY doel, soort ORDER BY aantal DESC, doel ASC LIMIT 50",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(named_params! { ":van": periode.van, ":nu": periode.nu }, |r| {
                Ok(json!({
                    "doel": r.get::<_, String>(0)?,
                    "soort": r.get::<_, String>(1)?,
                    "aantal": r.get::<_, i64>(2)?,
                    "bezoekers": r.get::<_, i64>(3)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            uit.push(row.map_err(|e| e.to_string())?);
        }
        uit
    };

    Ok(json!({
        "gegenereerd": nu_ms(),
        "dagen": dagen,
        "van": periode.van,
        "tot": periode.nu,
        "totalen": {
            "bezoekers": bezoekers,
            "nieuw": nieuw,
            "terugkerend": terugkerend,
            "sessies": sessies,
            "paginaweergaven": paginaweergaven,
            "klikken": klikken,
            "gem_sessieduur_ms": gem_duur_ms,
            "bounce_pct": bounce_pct,
            "vorige": vorige,
        },
        "reeks": reeks,
        "wie": wie,
        "waar": { "landen": landen, "steden": steden, "organisaties": organisaties },
        "wanneer": {
            "uren": uren,
            "weekdagen": weekdagen,
            "heatmap": heatmap,
            "recent": recent,
        },
        "wat": {
            "paginas": paginas,
            "instappaginas": instappaginas,
            "uitstappaginas": uitstappaginas,
            "bronnen": bronnen,
            "verwijzers": verwijzers,
            "campagnes": campagnes,
            "apparaten": apparaten,
            "browsers": browsers,
            "systemen": systemen,
            "talen": talen,
            "klikken": klikken_lijst,
        },
    }))
}

pub fn bezoeker_detail(conn: &Connection, id: &str) -> Result<Option<Value>, String> {
    if !geldige_id(id) {
        return Ok(None);
    }
    let bestaat: Option<i64> = conn
        .query_row("SELECT eerste_keer FROM bezoekers WHERE id = ?1", params![id], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    if bestaat.is_none() {
        return Ok(None);
    }
    let bezoeker = conn
        .query_row(
            "SELECT v.id, v.eerste_keer, v.laatste_keer, v.land_code, v.land, v.regio, v.stad,
                    v.organisatie, v.asn, v.browser, v.browser_versie, v.os, v.os_versie, v.toestel,
                    v.toestel_type, v.taal, v.scherm, v.latitude, v.longitude, v.tijdzone, v.ip_versie,
                    (SELECT COUNT(*) FROM sessies s WHERE s.bezoeker_id = v.id),
                    (SELECT COUNT(*) FROM paginaweergaven p WHERE p.bezoeker_id = v.id),
                    (SELECT COUNT(*) FROM klikken k WHERE k.bezoeker_id = v.id),
                    COALESCE((SELECT bron FROM sessies s WHERE s.bezoeker_id = v.id ORDER BY s.start ASC LIMIT 1), ''),
                    COALESCE((SELECT verwijzer FROM sessies s WHERE s.bezoeker_id = v.id ORDER BY s.start ASC LIMIT 1), ''),
                    COALESCE((SELECT campagne FROM sessies s WHERE s.bezoeker_id = v.id ORDER BY s.start ASC LIMIT 1), '')
             FROM bezoekers v WHERE v.id = ?1",
            params![id],
            |r| {
                Ok(json!({
                    "id": r.get::<_, String>(0)?,
                    "eerste_keer": r.get::<_, i64>(1)?,
                    "laatste_keer": r.get::<_, i64>(2)?,
                    "land_code": r.get::<_, String>(3)?,
                    "land": r.get::<_, String>(4)?,
                    "regio": r.get::<_, String>(5)?,
                    "stad": r.get::<_, String>(6)?,
                    "organisatie": r.get::<_, String>(7)?,
                    "asn": r.get::<_, String>(8)?,
                    "browser": r.get::<_, String>(9)?,
                    "browser_versie": r.get::<_, String>(10)?,
                    "os": r.get::<_, String>(11)?,
                    "os_versie": r.get::<_, String>(12)?,
                    "toestel": r.get::<_, String>(13)?,
                    "toestel_type": r.get::<_, String>(14)?,
                    "taal": r.get::<_, String>(15)?,
                    "scherm": r.get::<_, String>(16)?,
                    "latitude": r.get::<_, Option<f64>>(17)?,
                    "longitude": r.get::<_, Option<f64>>(18)?,
                    "tijdzone": r.get::<_, String>(19)?,
                    "ip_versie": r.get::<_, i64>(20)?,
                    "sessies_totaal": r.get::<_, i64>(21)?,
                    "paginaweergaven_totaal": r.get::<_, i64>(22)?,
                    "klikken_totaal": r.get::<_, i64>(23)?,
                    "bron": r.get::<_, String>(24)?,
                    "verwijzer": r.get::<_, String>(25)?,
                    "campagne": r.get::<_, String>(26)?,
                }))
            },
        )
        .map_err(|e| e.to_string())?;

    let sessies: Vec<Value> = {
        let mut stmt = conn
            .prepare(
                "SELECT id, start, eind, bron, verwijzer, campagne, landplaats, uitgangspagina, paginaweergaven
                 FROM sessies WHERE bezoeker_id = ?1 ORDER BY start DESC LIMIT 50",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, i64>(8)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut uit = Vec::new();
        for row in rows {
            let (id, start, eind, bron, verwijzer, campagne, landplaats, uitgangspagina, aantal) =
                row.map_err(|e| e.to_string())?;
            let mut stmt_w = conn
                .prepare(
                    "SELECT tijd, pad, titel, duur_ms, scroll_pct, verwijzer FROM paginaweergaven
                     WHERE sessie_id = ?1 ORDER BY tijd ASC",
                )
                .map_err(|e| e.to_string())?;
            let weergaven: Vec<Value> = stmt_w
                .query_map(params![id], |r| {
                    Ok(json!({
                        "tijd": r.get::<_, i64>(0)?,
                        "pad": r.get::<_, String>(1)?,
                        "titel": r.get::<_, String>(2)?,
                        "duur_ms": r.get::<_, i64>(3)?,
                        "scroll_pct": r.get::<_, i64>(4)?,
                        "verwijzer": r.get::<_, String>(5)?,
                    }))
                })
                .map_err(|e| e.to_string())?
                .flatten()
                .collect();
            let mut stmt_k = conn
                .prepare("SELECT tijd, pad, doel, soort FROM klikken WHERE sessie_id = ?1 ORDER BY tijd ASC")
                .map_err(|e| e.to_string())?;
            let klikken: Vec<Value> = stmt_k
                .query_map(params![id], |r| {
                    Ok(json!({
                        "tijd": r.get::<_, i64>(0)?,
                        "pad": r.get::<_, String>(1)?,
                        "doel": r.get::<_, String>(2)?,
                        "soort": r.get::<_, String>(3)?,
                    }))
                })
                .map_err(|e| e.to_string())?
                .flatten()
                .collect();
            uit.push(json!({
                "id": id,
                "start": start,
                "eind": eind,
                "duur_ms": (eind - start).max(0),
                "bron": bron,
                "verwijzer": verwijzer,
                "campagne": campagne,
                "landplaats": landplaats,
                "uitgangspagina": uitgangspagina,
                "paginaweergaven": aantal,
                "weergaven": weergaven,
                "klikken": klikken,
            }));
        }
        uit
    };

    Ok(Some(json!({ "bezoeker": bezoeker, "sessies": sessies })))
}

fn csv_veld(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub fn bezoekers_csv(conn: &Connection, dagen: i64) -> Result<String, String> {
    let periode = maak_periode(conn, dagen)?;
    let rijen = wie_rows(conn, periode.van, periode.nu, 100_000)?;
    let mut csv = String::from("\u{feff}bezoeker;eerste_bezoek;laatste_bezoek;sessies_in_periode;sessies_totaal;paginaweergaven;klikken;stad;regio;land;organisatie;asn;apparaat;type;browser;os;taal;bron;verwijzer;campagne;terugkerend\n");
    for r in rijen {
        let veld = |k: &str| r.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let getal = |k: &str| r.get(k).and_then(|v| v.as_i64()).unwrap_or(0);
        let velden = [
            veld("id").to_string(),
            lokaal_datum(getal("eerste_keer"), "%Y-%m-%d %H:%M"),
            lokaal_datum(getal("laatste_keer"), "%Y-%m-%d %H:%M"),
            getal("sessies").to_string(),
            getal("sessies_totaal").to_string(),
            getal("weergaven").to_string(),
            getal("klikken").to_string(),
            veld("stad").to_string(),
            veld("regio").to_string(),
            veld("land").to_string(),
            veld("organisatie").to_string(),
            veld("asn").to_string(),
            veld("toestel").to_string(),
            veld("toestel_type").to_string(),
            format!("{} {}", veld("browser"), veld("browser_versie")).trim().to_string(),
            format!("{} {}", veld("os"), veld("os_versie")).trim().to_string(),
            veld("taal").to_string(),
            veld("bron").to_string(),
            veld("verwijzer").to_string(),
            veld("campagne").to_string(),
            if r.get("terugkerend").and_then(|v| v.as_bool()).unwrap_or(false) { "ja" } else { "nee" }.to_string(),
        ];
        csv.push_str(&velden.iter().map(|v| csv_veld(v)).collect::<Vec<_>>().join(";"));
        csv.push('\n');
    }
    Ok(csv)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        conn.execute_batch(include_str!("schema.sql")).unwrap();
        conn
    }

    #[test]
    fn dagen_parser() {
        assert_eq!(parse_dagen(None), 30);
        assert_eq!(parse_dagen(Some("7")), 7);
        assert_eq!(parse_dagen(Some("0")), 0);
        assert_eq!(parse_dagen(Some("999")), 30);
    }

    #[test]
    fn lege_dashboard_werkt() {
        let conn = test_db();
        for dagen in [0, 1, 7, 30, 90, 365] {
            let d = dashboard(&conn, dagen).unwrap();
            assert_eq!(d["totalen"]["bezoekers"], 0);
            assert!(!d["reeks"].as_array().unwrap().is_empty());
        }
        assert_eq!(dashboard(&conn, 30).unwrap()["reeks"].as_array().unwrap().len(), 30);
    }

    #[test]
    fn bezoek_en_detail() {
        let mut conn = test_db();
        let geo = GeoIp::laad(None, None);
        let ctx = VerwerkContext { ua: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36", ip: None, geo: &geo };
        let invoer = BezoekIn { pad: "/cv/".into(), titel: "Cv".into(), verwijzer: "https://www.linkedin.com/".into(), ..Default::default() };
        let uit = verwerk_bezoek(&mut conn, &invoer, &ctx).unwrap().unwrap();
        verwerk_verblijf(&conn, &uit.bezoeker, &uit.weergave, 5000, 80).unwrap();
        verwerk_klik(&conn, &uit.bezoeker, "/cv/", "https://www.linkedin.com/in/p-hendriks", "extern").unwrap();
        let invoer2 = BezoekIn {
            bezoeker: uit.bezoeker.clone(),
            pad: "/projecten/".into(),
            titel: "Projecten".into(),
            verwijzer: "https://hendriks.pm/cv/".into(),
            ..Default::default()
        };
        let uit2 = verwerk_bezoek(&mut conn, &invoer2, &ctx).unwrap().unwrap();
        assert_eq!(uit.sessie, uit2.sessie, "tweede pagina binnen 30 min hoort bij dezelfde sessie");
        let d = dashboard(&conn, 30).unwrap();
        assert_eq!(d["totalen"]["bezoekers"], 1);
        assert_eq!(d["totalen"]["sessies"], 1);
        assert_eq!(d["totalen"]["klikken"], 1);
        assert_eq!(d["totalen"]["paginaweergaven"], 2);
        assert_eq!(d["wie"][0]["bron"], "LinkedIn");
        assert_eq!(d["wie"][0]["klikken"], 1);
        assert_eq!(d["wat"]["paginas"].as_array().unwrap().len(), 2);
        let detail = bezoeker_detail(&conn, &uit.bezoeker).unwrap().unwrap();
        assert_eq!(detail["sessies"].as_array().unwrap().len(), 1);
        assert_eq!(detail["sessies"][0]["weergaven"][0]["scroll_pct"], 80);
        assert_eq!(detail["sessies"][0]["klikken"].as_array().unwrap().len(), 1);
        let csv = bezoekers_csv(&conn, 30).unwrap();
        assert!(csv.contains("LinkedIn"));
    }
}
