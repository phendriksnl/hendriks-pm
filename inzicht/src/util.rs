//! Kleine hulpfuncties: tijd, tekst opschonen, verwijzers herkennen en herkomst controleren.

use chrono::{TimeZone, Utc};
use chrono_tz::Europe::Amsterdam;

pub fn nu_ms() -> i64 {
    Utc::now().timestamp_millis()
}

/// Kort tekst in tot maximaal `max` tekens (op karaktergrenzen) en haal stuurtekens eruit.
pub fn schoon(s: &str, max: usize) -> String {
    let schoon: String = s.chars().filter(|c| !c.is_control()).collect();
    let ingekort: String = schoon.trim().chars().take(max).collect();
    ingekort
}

/// Pad zonder query/fragment; None voor paden die we niet meetellen (dashboard/API).
pub fn normaliseer_pad(pad: &str) -> Option<String> {
    let pad = pad.split(['?', '#']).next().unwrap_or("");
    let pad = schoon(pad, 200);
    if !pad.starts_with('/') || pad.starts_with("//") {
        return None;
    }
    if pad.starts_with("/api/") || pad == "/api" || pad.starts_with("/inzicht") {
        return None;
    }
    Some(pad)
}

/// Alleen eenvoudige anonieme ID's accepteren (UUID's en vergelijkbare tekens).
pub fn geldige_id(s: &str) -> bool {
    let n = s.len();
    (8..=64).contains(&n) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn host_van_url(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("//"))?;
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.rsplit('@').next()?.split(':').next()?.trim().trim_end_matches('.');
    if host.is_empty() {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

fn zonder_www(host: &str) -> &str {
    host.strip_prefix("www.").unwrap_or(host)
}

pub fn is_eigen_host(host: &str) -> bool {
    matches!(zonder_www(host), "hendriks.pm" | "patrick.barfu.nl")
}

/// Herkomst van een sessie op basis van UTM-parameters en de verwijzer.
pub fn bron_bepalen(verwijzer: &str, utm_bron: &str, utm_medium: &str, utm_campagne: &str) -> (String, String) {
    let utm_bron = schoon(utm_bron, 60);
    let utm_medium = schoon(utm_medium, 60);
    let utm_campagne = schoon(utm_campagne, 100);
    let campagne = [utm_bron.as_str(), utm_medium.as_str(), utm_campagne.as_str()]
        .into_iter()
        .filter(|d| !d.is_empty())
        .collect::<Vec<_>>()
        .join(" / ");
    let campagne = schoon(&campagne, 180);

    if !utm_bron.is_empty() {
        return (format!("Campagne: {}", utm_bron), campagne);
    }

    (bron_van_verwijzer(verwijzer), campagne)
}

pub fn bron_van_verwijzer(verwijzer: &str) -> String {
    let Some(host) = host_van_url(verwijzer) else {
        return "Direct".into();
    };
    let h = zonder_www(&host);
    if is_eigen_host(h) {
        return "Intern".into();
    }
    let naam = if h == "linkedin.com" || h.ends_with(".linkedin.com") || h == "lnkd.in" {
        "LinkedIn"
    } else if h.contains("google.") {
        "Google"
    } else if h == "bing.com" || h.ends_with(".bing.com") {
        "Bing"
    } else if h.contains("duckduckgo.") {
        "DuckDuckGo"
    } else if h == "github.com" || h.ends_with(".github.com") {
        "GitHub"
    } else if h == "x.com" || h == "twitter.com" || h.ends_with(".twitter.com") {
        "X / Twitter"
    } else if h.contains("facebook.") || h == "fb.me" {
        "Facebook"
    } else if h == "news.ycombinator.com" {
        "Hacker News"
    } else if h.contains("reddit.") {
        "Reddit"
    } else if h.contains("indeed.") {
        "Indeed"
    } else if h.contains("mastodon") {
        "Mastodon"
    } else if h.contains("instagram.") {
        "Instagram"
    } else {
        return schoon(h, 100);
    };
    naam.into()
}

/// Controleert of een Origin/Referer bij een van de toegestane hosts hoort.
pub fn herkomst_toegestaan(origin: Option<&str>, referer: Option<&str>, toegestaan: &[String]) -> bool {
    let bron = origin.or(referer);
    let Some(bron) = bron else {
        // Geen Origin/Referer (bijv. curl of een privacy-browser): niet blokkeren.
        return true;
    };
    if bron == "null" {
        return false;
    }
    let Some(host) = host_van_url(bron) else {
        return false;
    };
    let host = zonder_www(&host);
    toegestaan.iter().any(|h| zonder_www(h) == host)
}

pub fn lokaal_datum(ms: i64, formaat: &str) -> String {
    match Amsterdam.timestamp_millis_opt(ms).single() {
        Some(dt) => dt.format(formaat).to_string(),
        None => String::new(),
    }
}

pub fn constante_tijd_gelijk(a: &[u8], b: &[u8]) -> bool {
    let mut verschil = a.len() ^ b.len();
    let n = a.len().max(b.len());
    for i in 0..n {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        verschil |= (x ^ y) as usize;
    }
    verschil == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paden_worden_opgeschoond() {
        assert_eq!(normaliseer_pad("/cv/?x=1#top").as_deref(), Some("/cv/"));
        assert_eq!(normaliseer_pad("/"), Some("/".into()));
        assert_eq!(normaliseer_pad("/inzicht/"), None);
        assert_eq!(normaliseer_pad("/api/analyse/bezoek"), None);
        assert_eq!(normaliseer_pad("cv"), None);
        assert_eq!(normaliseer_pad("//evil.example/"), None);
    }

    #[test]
    fn verwijzers_en_utm() {
        assert_eq!(bron_van_verwijzer(""), "Direct");
        assert_eq!(bron_van_verwijzer("https://www.linkedin.com/feed/"), "LinkedIn");
        assert_eq!(bron_van_verwijzer("https://www.google.nl/search?q=test"), "Google");
        assert_eq!(bron_van_verwijzer("https://hendriks.pm/cv/"), "Intern");
        assert_eq!(bron_van_verwijzer("https://example.org/artikel"), "example.org");
        assert_eq!(
            bron_bepalen("https://www.linkedin.com/", "linkedin", "social", "sollicitatie"),
            ("Campagne: linkedin".into(), "linkedin / social / sollicitatie".into())
        );
        assert_eq!(bron_bepalen("", "", "", ""), ("Direct".into(), "".into()));
    }

    #[test]
    fn host_parsen() {
        assert_eq!(host_van_url("https://www.linkedin.com/in/p-hendriks?x=1").as_deref(), Some("www.linkedin.com"));
        assert_eq!(host_van_url("http://user@Example.org:8080/a").as_deref(), Some("example.org"));
        assert_eq!(host_van_url("mailto:patrick@hendriks.pm"), None);
    }

    #[test]
    fn herkomst_controle() {
        let ok = vec!["hendriks.pm".to_string(), "patrick.barfu.nl".to_string(), "localhost".to_string()];
        assert!(herkomst_toegestaan(Some("https://hendriks.pm"), None, &ok));
        assert!(herkomst_toegestaan(Some("https://www.hendriks.pm"), None, &ok));
        assert!(herkomst_toegestaan(Some("http://localhost:8091"), None, &ok));
        assert!(herkomst_toegestaan(None, None, &ok));
        assert!(!herkomst_toegestaan(Some("https://evil.example"), None, &ok));
        assert!(!herkomst_toegestaan(Some("null"), None, &ok));
    }

    #[test]
    fn constante_tijd() {
        assert!(constante_tijd_gelijk(b"geheim", b"geheim"));
        assert!(!constante_tijd_gelijk(b"geheim", b"geheiM"));
        assert!(!constante_tijd_gelijk(b"geheim", b"geheim2"));
    }
}
