//! Vereenvoudigde FLEX-achtige zender en ontvanger voor het lab op hendriks.pm.
//!
//! Geen volledige FLEX-implementatie, wel dezelfde bouwstenen als het echte P2000-protocol:
//! - 2-FSK op 1600 baud met ±4,8 kHz frequentiezwaai (hier als complex basisband op 16 kHz);
//! - bitsynchronisatie (101010…) gevolgd door een 32-bit synchronisatiewoord;
//! - codewoorden van 32 bit: 21 databits + BCH(31,21)-pariteit + een even pariteitsbit, waardoor
//!   de ontvanger tot twee bitfouten per woord herstelt;
//! - alfanumerieke tekst als 7-bit tekens, drie per codewoord;
//! - interleaving per blok van 8 codewoorden, zodat een korte storing (burst) over meerdere woorden
//!   wordt uitgesmeerd en BCH hem kan repareren.
//!
//! De browser praat met de module via een paar `extern "C"`-functies (geen wasm-bindgen).

use std::f32::consts::PI;
use std::sync::Mutex;

pub const FS: f32 = 16_000.0;
pub const BAUD: f32 = 1_600.0;
pub const SPS: usize = 10; // samples per symbool
pub const DEV: f32 = 4_800.0;
pub const SYNC: u32 = 0x870C_78F3;
pub const FFT_N: usize = 256;
pub const HOP: usize = 128;
pub const MAX_TEKENS: usize = 120;
const GEN: u32 = 0b111_0110_1001; // x^10 + x^9 + x^8 + x^6 + x^5 + x^3 + 1
const KOP: u32 = 0xA5; // herkenningsteken in het kopwoord
const IDLE: u32 = 0x1F_FFFF;

// ───────────────────────── BCH(31,21) + pariteit ─────────────────────────

fn rest(mut v: u32) -> u32 {
    // v: 31 bits (21 data << 10 | pariteit); polynoomdeling door GEN
    for i in (10..31).rev() {
        if v & (1 << i) != 0 {
            v ^= GEN << (i - 10);
        }
    }
    v & 0x3FF
}

/// 21 databits → 32-bit codewoord: [21 data][10 BCH][1 even pariteit].
pub fn bch_codeer(data: u32) -> u32 {
    let d = data & 0x1F_FFFF;
    let w31 = (d << 10) | rest(d << 10);
    (w31 << 1) | (w31.count_ones() & 1)
}

fn syndroomtabel() -> &'static [u32; 1024] {
    static TABEL: std::sync::OnceLock<[u32; 1024]> = std::sync::OnceLock::new();
    TABEL.get_or_init(|| {
        let mut t = [u32::MAX; 1024];
        t[0] = 0;
        for i in 0..31 {
            t[rest(1 << i) as usize] = 1 << i;
            for j in (i + 1)..31 {
                let e = (1u32 << i) | (1 << j);
                t[rest(e) as usize] = e;
            }
        }
        t
    })
}

/// Codewoord → (21 databits, aantal herstelde bits), of `None` als het niet te herstellen is.
pub fn bch_decodeer(woord: u32) -> Option<(u32, u32)> {
    let w31 = woord >> 1;
    let e = syndroomtabel()[rest(w31) as usize];
    if e == u32::MAX {
        return None;
    }
    let goed = w31 ^ e;
    let mut n = e.count_ones();
    // De pariteitsbit telt mee als extra controle; een fout daarin alleen is ook een (herstelde) bitfout.
    if (goed.count_ones() & 1) != (woord & 1) {
        if n == 2 {
            return None; // drie fouten: BCH zou verkeerd "herstellen"
        }
        n += 1;
    }
    Some((goed >> 10, n))
}

// ───────────────────────── tekst ↔ codewoorden ─────────────────────────

/// Tekst → codewoorden (kopwoord + drie 7-bit tekens per woord), aangevuld tot een veelvoud van 8.
pub fn pak_tekst(tekst: &str) -> Vec<u32> {
    let tekens: Vec<u32> = tekst
        .chars()
        .map(|c| if c.is_ascii() && !c.is_ascii_control() { c as u32 } else { '?' as u32 })
        .take(MAX_TEKENS)
        .collect();
    let mut data = vec![(KOP << 13) | ((tekens.len() as u32) << 6)];
    for drie in tekens.chunks(3) {
        let mut d = 0;
        for (i, t) in drie.iter().enumerate() {
            d |= t << (7 * i);
        }
        data.push(d);
    }
    while data.len() % 8 != 0 {
        data.push(IDLE);
    }
    data.into_iter().map(bch_codeer).collect()
}

fn kop_lengte(data: u32) -> Option<usize> {
    (data >> 13 == KOP).then_some(((data >> 6) & 0x7F) as usize)
}

/// Codewoorden die nodig zijn voor `n` tekens (inclusief kopwoord, aangevuld tot 8).
pub fn woorden_voor(n: usize) -> usize {
    (1 + n.div_ceil(3)).div_ceil(8) * 8
}

// ───────────────────────── interleaving ─────────────────────────

/// 8 codewoorden → 256 bits: eerst bit 31 van alle acht woorden, dan bit 30, enz.
pub fn interleave(blok: &[u32]) -> Vec<bool> {
    let mut bits = Vec::with_capacity(256);
    for b in (0..32).rev() {
        for w in blok {
            bits.push(w >> b & 1 == 1);
        }
    }
    bits
}

pub fn deinterleave(bits: &[bool]) -> [u32; 8] {
    let mut w = [0u32; 8];
    for (i, &bit) in bits.iter().take(256).enumerate() {
        if bit {
            w[i % 8] |= 1 << (31 - i / 8);
        }
    }
    w
}

fn bits_van(w: u32) -> impl Iterator<Item = bool> {
    (0..32).rev().map(move |b| w >> b & 1 == 1)
}

/// Volledige bitstroom: bitsync (32× 10), synchronisatiewoord, dan de geïnterleavede blokken.
pub fn frame_bits(tekst: &str) -> Vec<bool> {
    let mut bits: Vec<bool> = (0..32).map(|i| i % 2 == 0).collect();
    bits.extend(bits_van(SYNC));
    for blok in pak_tekst(tekst).chunks(8) {
        bits.extend(interleave(blok));
    }
    bits
}

// ───────────────────────── zender ─────────────────────────

struct Rng(u32);
impl Rng {
    fn volgende(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 + 1.0) / (u32::MAX as f32 + 2.0)
    }
    fn gauss(&mut self) -> f32 {
        let (a, b) = (self.volgende(), self.volgende());
        (-2.0 * a.ln()).sqrt() * (2.0 * PI * b).cos()
    }
}

pub struct Zendopties {
    pub snr_db: f32,
    pub burst: bool,
    pub seed: u32,
}

/// Bits → complexe basisband (I, Q) op 16 kHz met ruis, een zwakke buurdraaggolf en eventueel een storing.
pub fn moduleer(bits: &[bool], opt: &Zendopties) -> Vec<[f32; 2]> {
    let mut rng = Rng(opt.seed.max(1));
    let stil = (FS * 0.12) as usize;
    let n = bits.len() * SPS + 2 * stil;
    let sigma = (10f32.powf(-opt.snr_db / 10.0) / 2.0).sqrt();
    let (mut fase, mut buur, mut freq) = (0f32, 0f32, 0f32);
    // Storing: ~20 bits lang, ergens in het eerste datablok (na sync).
    let burst_van = stil + (64 + 70) * SPS;
    let burst_tot = burst_van + 20 * SPS;
    let mut uit = Vec::with_capacity(n);
    for i in 0..n {
        let mut s = [0f32; 2];
        if i >= stil && i < stil + bits.len() * SPS {
            let doel = if bits[(i - stil) / SPS] { DEV } else { -DEV };
            freq += (doel - freq) * 0.55; // iets afgeronde overgangen: smallere spectrumvlekken
            fase = (fase + 2.0 * PI * freq / FS) % (2.0 * PI);
            let a = if opt.burst && (burst_van..burst_tot).contains(&i) { 0.04 } else { 1.0 };
            s = [a * fase.cos(), a * fase.sin()];
        }
        buur = (buur + 2.0 * PI * 6_400.0 / FS) % (2.0 * PI);
        s[0] += 0.08 * buur.cos() + sigma * rng.gauss();
        s[1] += 0.08 * buur.sin() + sigma * rng.gauss();
        uit.push(s);
    }
    uit
}

// ───────────────────────── FFT voor de waterval ─────────────────────────

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let hoek = -2.0 * PI / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (wr, wi) = ((hoek * k as f32).cos(), (hoek * k as f32).sin());
                let (a, b) = (start + k, start + k + len / 2);
                let tr = re[b] * wr - im[b] * wi;
                let ti = re[b] * wi + im[b] * wr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Spectrum (−8 … +8 kHz, links naar rechts) van FFT_N samples vanaf `van`, geschaald naar 0..1.
pub fn spectrum(iq: &[[f32; 2]], van: usize, uit: &mut [f32; FFT_N]) {
    let mut re = [0f32; FFT_N];
    let mut im = [0f32; FFT_N];
    for k in 0..FFT_N {
        let w = 0.5 - 0.5 * (2.0 * PI * k as f32 / (FFT_N - 1) as f32).cos();
        if let Some(s) = iq.get(van + k) {
            re[k] = s[0] * w;
            im[k] = s[1] * w;
        }
    }
    fft(&mut re, &mut im);
    for k in 0..FFT_N {
        let bron = (k + FFT_N / 2) % FFT_N; // fftshift
        let p = re[bron] * re[bron] + im[bron] * im[bron];
        let db = 10.0 * (p + 1e-9).log10();
        uit[k] = ((db - 8.0) / 34.0).clamp(0.0, 1.0);
    }
}

// ───────────────────────── ontvanger ─────────────────────────

#[derive(Default)]
pub struct Ontvanger {
    disc: Vec<f32>,
    vorig: [f32; 2],
    sync: Option<(usize, usize)>, // (fase, eerste databit)
    lengte: Option<usize>,
    blokken: usize,
    pub tekst: Vec<u8>,
    pub hersteld: u32,
    pub kapot: u32,
    pub zacht: Vec<f32>,
    pub klaar: bool,
}

impl Ontvanger {
    pub fn voer(&mut self, iq: &[[f32; 2]]) {
        for s in iq {
            // FM-discriminator: faseverschil tussen opeenvolgende samples
            let re = s[0] * self.vorig[0] + s[1] * self.vorig[1];
            let im = s[1] * self.vorig[0] - s[0] * self.vorig[1];
            self.disc.push(im.atan2(re) / (2.0 * PI * DEV / FS));
            self.vorig = *s;
        }
        if self.sync.is_none() {
            self.zoek_sync();
        }
        self.decodeer();
    }

    fn zacht_bit(&self, fase: usize, k: usize) -> Option<f32> {
        let van = fase + k * SPS;
        let s = self.disc.get(van + 2..van + SPS - 1)?; // randen van het symbool overslaan
        Some(s.iter().sum::<f32>() / s.len() as f32)
    }

    fn zoek_sync(&mut self) {
        let mut beste: Option<(u32, f32, usize, usize)> = None;
        for fase in 0..SPS {
            let n = (self.disc.len().saturating_sub(fase)) / SPS;
            if n < 32 {
                continue;
            }
            let mut reg = 0u32;
            let mut kracht = 0f32;
            let mut zachte = Vec::with_capacity(n);
            for k in 0..n {
                let z = self.zacht_bit(fase, k).unwrap_or(0.0);
                zachte.push(z.abs());
                reg = (reg << 1) | (z > 0.0) as u32;
                kracht += z.abs();
                if k >= 32 {
                    kracht -= zachte[k - 32];
                }
                if k >= 31 {
                    let afstand = (reg ^ SYNC).count_ones();
                    if afstand <= 2 {
                        let kandidaat = (afstand, kracht, fase, k + 1);
                        let beter = match beste {
                            None => true,
                            Some((a, kr, _, _)) => afstand < a || (afstand == a && kracht > kr),
                        };
                        if beter {
                            beste = Some(kandidaat);
                        }
                    }
                }
            }
        }
        if let Some((_, _, fase, start)) = beste {
            // Pas vastleggen als er na het synchronisatiewoord al wat data binnen is (dan is de fase zeker).
            if self.disc.len() >= fase + (start + 16) * SPS {
                self.sync = Some((fase, start));
            }
        }
    }

    fn decodeer(&mut self) {
        let Some((fase, start)) = self.sync else { return };
        loop {
            if self.klaar {
                return;
            }
            let eerste = start + self.blokken * 256;
            if self.disc.len() < fase + (eerste + 256) * SPS + SPS {
                return;
            }
            let zacht: Vec<f32> = (0..256).map(|k| self.zacht_bit(fase, eerste + k).unwrap_or(0.0)).collect();
            self.zacht = zacht.clone();
            let bits: Vec<bool> = zacht.iter().map(|&z| z > 0.0).collect();
            let woorden = deinterleave(&bits);
            for (i, w) in woorden.iter().enumerate() {
                let data = match bch_decodeer(*w) {
                    Some((d, n)) => {
                        self.hersteld += n;
                        Some(d)
                    }
                    None => {
                        self.kapot += 1;
                        None
                    }
                };
                if self.blokken == 0 && i == 0 {
                    match data.and_then(kop_lengte) {
                        Some(n) => self.lengte = Some(n),
                        None => {
                            self.klaar = true; // zonder kopwoord weten we niet hoe lang het bericht is
                            return;
                        }
                    }
                    continue;
                }
                let n = self.lengte.unwrap_or(0);
                for j in 0..3 {
                    if self.tekst.len() >= n {
                        break;
                    }
                    self.tekst.push(match data {
                        Some(d) => ((d >> (7 * j)) & 0x7F) as u8,
                        None => b'?',
                    });
                }
            }
            self.blokken += 1;
            if self.blokken * 8 >= woorden_voor(self.lengte.unwrap_or(0)) {
                self.klaar = true;
            }
        }
    }
}

// ───────────────────────── koppeling met de browser ─────────────────────────

struct Staat {
    invoer: Vec<u8>,
    iq: Vec<[f32; 2]>,
    pos: usize,
    ontvanger: Ontvanger,
    rij: [f32; FFT_N],
    zacht: [f32; 256],
}

static STAAT: Mutex<Option<Staat>> = Mutex::new(None);

fn met<R>(f: impl FnOnce(&mut Staat) -> R) -> R {
    let mut g = STAAT.lock().unwrap();
    let s = g.get_or_insert_with(|| Staat {
        invoer: vec![0; 256],
        iq: Vec::new(),
        pos: 0,
        ontvanger: Ontvanger::default(),
        rij: [0.0; FFT_N],
        zacht: [0.0; 256],
    });
    f(s)
}

/// Buffer (256 bytes) waar de browser de tekst in zet.
#[unsafe(no_mangle)]
pub extern "C" fn flex_invoer() -> *mut u8 {
    met(|s| s.invoer.as_mut_ptr())
}

/// Zendt `len` bytes uit de invoerbuffer bij `snr_x10` (dB × 10); geeft het aantal samples.
#[unsafe(no_mangle)]
pub extern "C" fn flex_zend(len: u32, snr_x10: i32, burst: u32, seed: u32) -> u32 {
    met(|s| {
        let tekst = String::from_utf8_lossy(&s.invoer[..(len as usize).min(256)]).into_owned();
        let opt = Zendopties { snr_db: snr_x10 as f32 / 10.0, burst: burst != 0, seed };
        s.iq = moduleer(&frame_bits(&tekst), &opt);
        s.pos = 0;
        s.ontvanger = Ontvanger::default();
        s.iq.len() as u32
    })
}

/// Eén stap van HOP samples: nieuwe spectrumrij + ontvanger bijwerken. 0 = klaar.
#[unsafe(no_mangle)]
pub extern "C" fn flex_stap() -> u32 {
    met(|s| {
        if s.pos >= s.iq.len() {
            return 0;
        }
        spectrum(&s.iq, s.pos, &mut s.rij);
        let tot = (s.pos + HOP).min(s.iq.len());
        let stuk = s.iq[s.pos..tot].to_vec();
        s.ontvanger.voer(&stuk);
        for (d, z) in s.zacht.iter_mut().zip(s.ontvanger.zacht.iter()) {
            *d = *z;
        }
        s.pos = tot;
        1
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn flex_rij() -> *const f32 {
    met(|s| s.rij.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn flex_zacht() -> *const f32 {
    met(|s| s.zacht.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn flex_tekst() -> *const u8 {
    met(|s| s.ontvanger.tekst.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn flex_tekst_len() -> u32 {
    met(|s| s.ontvanger.tekst.len() as u32)
}
/// Bit 0: gesynchroniseerd, bit 1: klaar, bit 2: lengte bekend.
#[unsafe(no_mangle)]
pub extern "C" fn flex_status() -> u32 {
    met(|s| {
        let o = &s.ontvanger;
        o.sync.is_some() as u32 | (o.klaar as u32) << 1 | (o.lengte.is_some() as u32) << 2
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn flex_hersteld() -> u32 {
    met(|s| s.ontvanger.hersteld)
}
#[unsafe(no_mangle)]
pub extern "C" fn flex_kapot() -> u32 {
    met(|s| s.ontvanger.kapot)
}
#[unsafe(no_mangle)]
pub extern "C" fn flex_lengte() -> u32 {
    met(|s| s.ontvanger.lengte.unwrap_or(0) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ontvang(tekst: &str, snr: f32, burst: bool, seed: u32) -> Ontvanger {
        let iq = moduleer(&frame_bits(tekst), &Zendopties { snr_db: snr, burst, seed });
        let mut o = Ontvanger::default();
        for stuk in iq.chunks(HOP) {
            o.voer(stuk);
        }
        o
    }

    #[test]
    fn bch_herstelt_twee_fouten_en_weigert_drie() {
        let w = bch_codeer(0x15_A5A5);
        assert_eq!(bch_decodeer(w), Some((0x15_A5A5, 0)));
        assert_eq!(bch_decodeer(w ^ (1 << 7)), Some((0x15_A5A5, 1)));
        assert_eq!(bch_decodeer(w ^ (1 << 3) ^ (1 << 30)), Some((0x15_A5A5, 2)));
        assert_eq!(bch_decodeer(w ^ 1), Some((0x15_A5A5, 1)));
        assert_eq!(bch_decodeer(w ^ (1 << 3) ^ (1 << 12) ^ (1 << 30)), None);
    }

    #[test]
    fn interleave_is_omkeerbaar() {
        let blok: Vec<u32> = (0..8).map(|i| bch_codeer(i * 12345)).collect();
        assert_eq!(deinterleave(&interleave(&blok)).to_vec(), blok);
    }

    #[test]
    fn schone_ontvangst_geeft_de_tekst_terug() {
        let t = "P 1 BDH-01 Gebouwbrand Marktstraat Sneek 021131";
        let o = ontvang(t, 30.0, false, 7);
        assert!(o.klaar);
        assert_eq!(String::from_utf8(o.tekst).unwrap(), t);
        assert_eq!(o.kapot, 0);
    }

    #[test]
    fn storing_wordt_hersteld_dankzij_interleaving() {
        let t = "A1 Ambulance met spoed naar het Antonius Sneek";
        let o = ontvang(t, 30.0, true, 3);
        assert_eq!(String::from_utf8(o.tekst).unwrap(), t);
        assert!(o.hersteld > 0, "de storing had bitfouten moeten geven");
    }

    #[test]
    fn veel_ruis_geeft_vraagtekens_of_geen_sync() {
        let o = ontvang("Testbericht met veel ruis erop", -8.0, false, 11);
        let t = String::from_utf8(o.tekst).unwrap();
        assert_ne!(t, "Testbericht met veel ruis erop");
    }
}

#[cfg(test)]
mod meting {
    #[test]
    #[ignore]
    fn drempel() {
        for snr in [-6.0f32, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0] {
            let mut goed = 0;
            for seed in 1..=20 {
                let iq = super::moduleer(&super::frame_bits("Drempeltest P2000 Sneek 123"), &super::Zendopties { snr_db: snr, burst: false, seed });
                let mut o = super::Ontvanger::default();
                for s in iq.chunks(super::HOP) { o.voer(s); }
                if o.tekst == b"Drempeltest P2000 Sneek 123" { goed += 1; }
            }
            println!("snr {snr}: {goed}/20");
        }
    }
}

#[cfg(test)]
mod niveaus {
    #[test]
    #[ignore]
    fn spectrumniveaus() {
        for snr in [4.0f32, 12.0, 24.0] {
            let iq = super::moduleer(&super::frame_bits("Niveau test P2000 Sneek"), &super::Zendopties { snr_db: snr, burst: false, seed: 5 });
            let mut alle = Vec::new();
            let mut uit = [0f32; super::FFT_N];
            let mut pos = 3000;
            while pos + 256 < iq.len() - 3000 { super::spectrum(&iq, pos, &mut uit); alle.extend_from_slice(&uit); pos += 128; }
            alle.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let q = |f: f32| alle[((alle.len() - 1) as f32 * f) as usize];
            println!("snr {snr}: p10 {:.2} p50 {:.2} p90 {:.2} p99 {:.2} max {:.2}", q(0.1), q(0.5), q(0.9), q(0.99), q(1.0));
        }
    }
}
