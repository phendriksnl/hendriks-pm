//! Geo- en netwerkinformatie uit lokale DB-IP Lite-databases (MaxMind DB-formaat).
//! De IP-adressen worden alleen tijdens het verzoek opgezocht en nooit opgeslagen.

use maxminddb::Reader;
use serde::Deserialize;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use crate::util::schoon;

#[derive(Debug, Clone, Default)]
pub struct GeoInfo {
    pub land_code: String,
    pub land: String,
    pub regio: String,
    pub stad: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub tijdzone: String,
    pub asn: String,
    pub organisatie: String,
    pub ip_versie: i64,
}

#[derive(Deserialize, Default)]
struct Talen {
    #[serde(default)]
    en: Option<String>,
}

#[derive(Deserialize, Default)]
struct Naam {
    #[serde(default)]
    names: Talen,
}

#[derive(Deserialize, Default)]
struct Land {
    #[serde(default)]
    iso_code: Option<String>,
    #[serde(default)]
    names: Talen,
}

#[derive(Deserialize, Default)]
struct Locatie {
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
    #[serde(default)]
    time_zone: Option<String>,
}

#[derive(Deserialize, Default)]
struct StadRecord {
    #[serde(default)]
    city: Naam,
    #[serde(default)]
    country: Land,
    #[serde(default)]
    subdivisions: Vec<Naam>,
    #[serde(default)]
    location: Locatie,
}

#[derive(Deserialize, Default)]
struct AsnRecord {
    #[serde(default)]
    autonomous_system_number: Option<u32>,
    #[serde(default)]
    autonomous_system_organization: Option<String>,
}

pub struct GeoIp {
    stad: Option<Reader<Vec<u8>>>,
    asn: Option<Reader<Vec<u8>>>,
    stad_pad: Option<PathBuf>,
    asn_pad: Option<PathBuf>,
}

fn zoek_mmdb(root: &Path, kern: &str, diepte: u8) -> Option<PathBuf> {
    if root.is_file() {
        let naam = root.file_name()?.to_string_lossy().to_ascii_lowercase();
        return (naam.contains(kern) && naam.ends_with(".mmdb")).then(|| root.to_path_buf());
    }
    if diepte == 0 || !root.is_dir() {
        return None;
    }
    let mut kandidaten: Vec<PathBuf> = fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            if p.is_dir() {
                true
            } else {
                let naam = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
                naam.contains(kern) && naam.ends_with(".mmdb")
            }
        })
        .collect();
    kandidaten.sort();
    for p in kandidaten {
        if p.is_file() {
            return Some(p);
        }
        if let Some(gevonden) = zoek_mmdb(&p, kern, diepte - 1) {
            return Some(gevonden);
        }
    }
    None
}

impl GeoIp {
    pub fn laad(stad_root: Option<&str>, asn_root: Option<&str>) -> Self {
        let stad_pad = stad_root.and_then(|r| zoek_mmdb(Path::new(r), "city", 5));
        let asn_pad = asn_root.and_then(|r| zoek_mmdb(Path::new(r), "asn", 5));
        let stad = stad_pad.as_ref().and_then(|p| match Reader::open_readfile(p) {
            Ok(r) => Some(r),
            Err(e) => {
                tracing::warn!("DB-IP city-database {} niet leesbaar: {e}", p.display());
                None
            }
        });
        let asn = asn_pad.as_ref().and_then(|p| match Reader::open_readfile(p) {
            Ok(r) => Some(r),
            Err(e) => {
                tracing::warn!("DB-IP ASN-database {} niet leesbaar: {e}", p.display());
                None
            }
        });
        if stad.is_none() {
            tracing::warn!("Geen DB-IP city-database gevonden; locatie blijft leeg");
        }
        if asn.is_none() {
            tracing::warn!("Geen DB-IP ASN-database gevonden; netwerk/organisatie blijft leeg");
        }
        Self { stad, asn, stad_pad, asn_pad }
    }

    pub fn paden(&self) -> (Option<&Path>, Option<&Path>) {
        (self.stad_pad.as_deref(), self.asn_pad.as_deref())
    }

    pub fn zoek(&self, ip: IpAddr) -> GeoInfo {
        let mut info = GeoInfo { ip_versie: if ip.is_ipv4() { 4 } else { 6 }, ..Default::default() };

        if let Some(reader) = &self.stad {
            if let Ok(kijk) = reader.lookup(ip) {
                if let Ok(Some(rec)) = kijk.decode::<StadRecord>() {
                    info.land_code = schoon(rec.country.iso_code.as_deref().unwrap_or(""), 8).to_ascii_uppercase();
                    info.land = schoon(rec.country.names.en.as_deref().unwrap_or(""), 80);
                    info.regio = rec
                        .subdivisions
                        .first()
                        .and_then(|s| s.names.en.as_deref())
                        .map(|s| schoon(s, 80))
                        .unwrap_or_default();
                    info.stad = schoon(rec.city.names.en.as_deref().unwrap_or(""), 80);
                    info.latitude = rec.location.latitude;
                    info.longitude = rec.location.longitude;
                    info.tijdzone = schoon(rec.location.time_zone.as_deref().unwrap_or(""), 60);
                }
            }
        }

        if let Some(reader) = &self.asn {
            if let Ok(kijk) = reader.lookup(ip) {
                if let Ok(Some(rec)) = kijk.decode::<AsnRecord>() {
                    if let Some(nr) = rec.autonomous_system_number {
                        info.asn = format!("AS{nr}");
                    }
                    info.organisatie = schoon(rec.autonomous_system_organization.as_deref().unwrap_or(""), 120);
                }
            }
        }

        info
    }
}
