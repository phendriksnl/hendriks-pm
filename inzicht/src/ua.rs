//! Eenvoudige User-Agent-herkenning (device, OS, browser) zonder externe databases.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UaInfo {
    pub browser: String,
    pub browser_versie: String,
    pub os: String,
    pub os_versie: String,
    pub toestel: String,
    pub toestel_type: String,
}

pub fn is_bot(ua: &str) -> bool {
    let ua = ua.trim();
    if ua.len() < 12 {
        return true;
    }
    let l = ua.to_ascii_lowercase();
    const BOTS: &[&str] = &[
        "bot", "crawler", "spider", "slurp", "bingpreview", "facebookexternalhit", "embedly", "curl/", "wget/",
        "python-requests", "python-urllib", "httpclient", "go-http-client", "headlesschrome", "phantomjs",
        "lighthouse", "pagespeed", "uptime", "check_http", "monitor", "ahrefs", "semrush", "mj12", "dataprovider",
        "yandex", "baiduspider", "applebot", "petalbot", "gptbot", "claudebot", "ccbot", "amazonbot", "bytespider",
        "postmanruntime", "insomnia", "libwww-perl", "java/", "okhttp",
    ];
    BOTS.iter().any(|b| l.contains(b))
}

fn na(ua: &str, marker: &str) -> Option<String> {
    let pos = ua.find(marker)?;
    let rest = &ua[pos + marker.len()..];
    let eind = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_')).unwrap_or(rest.len());
    let waarde = rest[..eind].trim_matches('.').replace('_', ".");
    if waarde.is_empty() { None } else { Some(waarde) }
}

fn major(versie: &str) -> String {
    versie.split('.').next().unwrap_or(versie).to_string()
}

fn eerste_van(ua: &str, markers: &[&str]) -> Option<String> {
    for m in markers {
        if let Some(v) = na(ua, m) {
            return Some(v);
        }
    }
    None
}

pub fn parse_ua(ua: &str) -> UaInfo {
    let mut info = UaInfo::default();
    if ua.trim().is_empty() {
        info.browser = "Onbekend".into();
        info.os = "Onbekend".into();
        info.toestel = "Onbekend".into();
        info.toestel_type = "onbekend".into();
        return info;
    }

    // Besturingssysteem
    if ua.contains("Windows NT") {
        info.os = "Windows".into();
        info.os_versie = match na(ua, "Windows NT ").as_deref() {
            Some("10.0") => "10/11".into(),
            Some("6.3") => "8.1".into(),
            Some("6.2") => "8".into(),
            Some("6.1") => "7".into(),
            Some(v) => v.to_string(),
            None => String::new(),
        };
    } else if ua.contains("iPhone") || ua.contains("iPad") || ua.contains("iPod") {
        info.os = "iOS".into();
        info.os_versie = na(ua, "OS ").map(|v| major(&v)).unwrap_or_default();
    } else if ua.contains("Android") {
        info.os = "Android".into();
        info.os_versie = na(ua, "Android ").map(|v| major(&v)).unwrap_or_default();
    } else if ua.contains("CrOS") {
        info.os = "ChromeOS".into();
    } else if ua.contains("Mac OS X") {
        info.os = "macOS".into();
        info.os_versie = na(ua, "Mac OS X ").map(|v| major(&v)).unwrap_or_default();
    } else if ua.contains("Linux") {
        info.os = "Linux".into();
    } else {
        info.os = "Onbekend".into();
    }

    // Browser (volgorde is belangrijk: Edge/Opera/Samsung hebben ook Chrome in hun UA)
    if let Some(v) = eerste_van(ua, &["Edg/", "Edge/", "EdgA/", "EdgiOS/"]) {
        info.browser = "Edge".into();
        info.browser_versie = major(&v);
    } else if let Some(v) = eerste_van(ua, &["OPR/", "Opera/"]) {
        info.browser = "Opera".into();
        info.browser_versie = major(&v);
    } else if let Some(v) = eerste_van(ua, &["SamsungBrowser/"]) {
        info.browser = "Samsung Internet".into();
        info.browser_versie = major(&v);
    } else if let Some(v) = eerste_van(ua, &["FxiOS/", "Firefox/"]) {
        info.browser = "Firefox".into();
        info.browser_versie = major(&v);
    } else if let Some(v) = eerste_van(ua, &["CriOS/", "Chrome/"]) {
        info.browser = "Chrome".into();
        info.browser_versie = major(&v);
    } else if ua.contains("Safari/") {
        info.browser = "Safari".into();
        info.browser_versie = eerste_van(ua, &["Version/"]).map(|v| major(&v)).unwrap_or_default();
    } else if ua.to_ascii_lowercase().contains("curl/") {
        info.browser = "curl".into();
    } else {
        info.browser = "Onbekend".into();
    }

    // Toestel en type
    let l = ua.to_ascii_lowercase();
    if ua.contains("iPad") || (ua.contains("Android") && !ua.contains("Mobile")) || l.contains("tablet") {
        info.toestel_type = "tablet".into();
        info.toestel = if ua.contains("iPad") { "Apple iPad".into() } else { "Android-tablet".into() };
    } else if ua.contains("iPhone") || ua.contains("iPod") || ua.contains("Mobile") {
        info.toestel_type = "mobiel".into();
        info.toestel = if ua.contains("iPhone") {
            "Apple iPhone".into()
        } else if ua.contains("Android") {
            android_model(ua).unwrap_or_else(|| "Android-telefoon".into())
        } else {
            "Mobiel".into()
        };
    } else {
        info.toestel_type = "desktop".into();
        info.toestel = if ua.contains("Macintosh") {
            "Apple Mac".into()
        } else if ua.contains("Windows") {
            "Windows-pc".into()
        } else if ua.contains("CrOS") {
            "Chromebook".into()
        } else if ua.contains("Linux") {
            "Linux-pc".into()
        } else {
            "Onbekend".into()
        };
    }

    info
}

fn android_model(ua: &str) -> Option<String> {
    let rest = ua.split("Android ").nth(1)?;
    let rest = rest.split(';').nth(1)?.trim();
    let model = rest.split(" Build").next()?.trim();
    if model.is_empty() || model.eq_ignore_ascii_case("wv") || model.eq_ignore_ascii_case("k") {
        return None;
    }
    Some(model.chars().take(40).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn botdetectie() {
        assert!(is_bot("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)"));
        assert!(is_bot("curl/8.5.0"));
        assert!(is_bot(""));
        assert!(!is_bot(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
        ));
    }

    #[test]
    fn chrome_windows() {
        let u = parse_ua(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        );
        assert_eq!(u.browser, "Chrome");
        assert_eq!(u.browser_versie, "131");
        assert_eq!(u.os, "Windows");
        assert_eq!(u.os_versie, "10/11");
        assert_eq!(u.toestel_type, "desktop");
    }

    #[test]
    fn edge_en_safari() {
        let edge = parse_ua("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0");
        assert_eq!(edge.browser, "Edge");
        assert_eq!(edge.browser_versie, "131");

        let safari = parse_ua("Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1");
        assert_eq!(safari.browser, "Safari");
        assert_eq!(safari.browser_versie, "18");
        assert_eq!(safari.os, "iOS");
        assert_eq!(safari.os_versie, "18");
        assert_eq!(safari.toestel_type, "mobiel");
        assert_eq!(safari.toestel, "Apple iPhone");
    }

    #[test]
    fn android_en_ipad() {
        let android = parse_ua("Mozilla/5.0 (Linux; Android 14; Pixel 8 Pro Build/AP2A.240805.005) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36");
        assert_eq!(android.os, "Android");
        assert_eq!(android.os_versie, "14");
        assert_eq!(android.browser, "Chrome");
        assert_eq!(android.toestel_type, "mobiel");
        assert_eq!(android.toestel, "Pixel 8 Pro");

        let ipad = parse_ua("Mozilla/5.0 (iPad; CPU OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1");
        assert_eq!(ipad.os, "iOS");
        assert_eq!(ipad.toestel_type, "tablet");
        assert_eq!(ipad.toestel, "Apple iPad");
    }
}
