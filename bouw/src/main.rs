//! Bouwt hendriks.pm: leest `inhoud/` (TOML + Markdown) en `web/`, schrijft een statische site naar `dist/`.
//! Alle inhoud staat als gewone, semantische HTML in de pagina's; JavaScript voegt alleen effecten en
//! interactie toe. Gebruik: `cargo run -p bouw --release` (of `./bouw.sh`, dat ook de WASM bouwt).

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

// ───────────────────────── inhoud ─────────────────────────

#[derive(Deserialize)]
struct Site {
    naam: String,
    titel: String,
    ondertitel: String,
    woonplaats: String,
    email: String,
    url: String,
    linkedin: String,
    github: String,
    /// Profielfoto in web/img/ (vierkant).
    portret: Option<String>,
    tagline: String,
    kernwoorden: Vec<String>,
    profiel: String,
    domein: Vec<Domein>,
}

#[derive(Deserialize, Clone)]
struct Domein {
    id: String,
    naam: String,
    scene: String,
    tekst: String,
    #[serde(default = "waar")]
    pijler: bool,
}
fn waar() -> bool {
    true
}

#[derive(Deserialize, Default)]
struct Persoon {
    #[serde(default)]
    citaat: String,
    #[serde(default)]
    intro: String,
    #[serde(default)]
    kenmerk: Vec<Kenmerk>,
}

#[derive(Deserialize, Default)]
struct Kenmerk {
    titel: String,
    tekst: String,
}

#[derive(Deserialize, Default)]
struct Oplossing {
    titel: String,
    domein: String,
    vraagstuk: String,
    aanpak: String,
    #[serde(default)]
    projecten: Vec<String>,
}

#[derive(Deserialize)]
struct Cv {
    #[serde(default)]
    persoon: Persoon,
    #[serde(default)]
    oplossing: Vec<Oplossing>,
    kwalificaties: Vec<String>,
    werk: Vec<Werk>,
    opleiding: Vec<Opleiding>,
    vaardigheid: Vec<Vaardigheid>,
    nevenactiviteiten: Neven,
    publicatie: Publicatie,
}

#[derive(Deserialize)]
struct Werk {
    rol: String,
    organisatie: String,
    plaats: String,
    van: Option<String>,
    tot: Option<String>,
    periode: Option<String>,
    domeinen: Vec<String>,
    tags: Vec<String>,
    tekst: String,
    #[serde(default)]
    punten: Vec<String>,
    project: Option<String>,
}

#[derive(Deserialize)]
struct Opleiding {
    naam: String,
    instelling: String,
    periode: String,
    tekst: Option<String>,
}

#[derive(Deserialize)]
struct Vaardigheid {
    domein: String,
    naam: Option<String>,
    items: Vec<String>,
}

#[derive(Deserialize)]
struct Neven {
    vrijwilligerswerk: Vec<String>,
    interesses: Vec<String>,
}

#[derive(Deserialize)]
struct Publicatie {
    titel: String,
    auteurs: Vec<String>,
    tijdschrift: String,
    deel: String,
    artikel: String,
    jaar: String,
    conferentie: String,
    doi: String,
    bijdrage: String,
}

#[derive(Deserialize)]
struct ProjectKop {
    titel: String,
    kort: String,
    status: String,
    url: Option<String>,
    afbeelding: Option<String>,
    /// Alt-tekst voor de afbeelding; standaard "Schermafbeelding van <titel>".
    alt: Option<String>,
    rol: Option<String>,
    stack: Vec<String>,
    domeinen: Vec<String>,
    scene: String,
}

fn post_alt(k: &PostKop) -> String {
    k.alt.clone().unwrap_or_else(|| format!("Illustratie bij {}", k.titel))
}

/// `,"image":"…"` voor JSON-LD als er een (niet-SVG) afbeelding is.
fn beeld_ld(c: &Ctx, a: Option<&str>) -> String {
    a.filter(|b| !b.ends_with(".svg")).map(|b| format!(r#","image":"{}/img/{}""#, c.site.url, b)).unwrap_or_default()
}

fn alt_tekst(k: &ProjectKop) -> String {
    k.alt.clone().unwrap_or_else(|| format!("Schermafbeelding van {}", k.titel))
}

struct Project {
    slug: String,
    kop: ProjectKop,
    html: String,
}

#[derive(Deserialize)]
struct PostKop {
    titel: String,
    datum: String,
    samenvatting: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default = "sterren")]
    scene: String,
    /// Kopbeeld in web/img/ (16:9), ook gebruikt als og:image.
    afbeelding: Option<String>,
    /// Alt-tekst voor het kopbeeld; standaard "Illustratie bij <titel>".
    alt: Option<String>,
}
fn sterren() -> String {
    "sterren".into()
}

struct Post {
    slug: String,
    kop: PostKop,
    html: String,
    leestijd: usize,
}

// ───────────────────────── hulpjes ─────────────────────────

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

fn json(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '<' => o.push_str("\\u003c"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn json_lijst(v: &[String]) -> String {
    format!("[{}]", v.iter().map(|s| json(s)).collect::<Vec<_>>().join(","))
}

fn slugify(s: &str) -> String {
    let mut o = String::new();
    for c in s.to_lowercase().chars() {
        let c = match c {
            'à' | 'á' | 'ä' | 'â' => 'a',
            'è' | 'é' | 'ë' | 'ê' => 'e',
            'ï' | 'í' | 'î' => 'i',
            'ö' | 'ó' | 'ô' => 'o',
            'ü' | 'ú' | 'û' => 'u',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            o.push(c);
        } else if !o.ends_with('-') && !o.is_empty() {
            o.push('-');
        }
    }
    o.trim_end_matches('-').to_string()
}

const MAANDEN: [&str; 12] = ["jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec"];
const MAANDEN_LANG: [&str; 12] = [
    "januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december",
];

fn maand(s: &str) -> String {
    // "2023-07" → "jul 2023"; "2014" → "2014"
    match s.split_once('-') {
        Some((j, m)) => format!("{} {}", MAANDEN[m.parse::<usize>().unwrap_or(1).clamp(1, 12) - 1], j),
        None => s.to_string(),
    }
}

fn datum_lang(s: &str) -> String {
    let d: Vec<&str> = s.split('-').collect();
    if d.len() == 3 {
        let m = d[1].parse::<usize>().unwrap_or(1).clamp(1, 12);
        format!("{} {} {}", d[2].trim_start_matches('0'), MAANDEN_LANG[m - 1], d[0])
    } else {
        s.to_string()
    }
}

fn periode(w: &Werk) -> String {
    if let Some(p) = &w.periode {
        return p.clone();
    }
    let van = w.van.as_deref().map(maand).unwrap_or_default();
    let tot = w.tot.as_deref().map(maand).unwrap_or_else(|| "heden".into());
    format!("{van} – {tot}")
}

/// FNV-1a, voor cache-busting van CSS/JS (`?v=…`).
fn hash(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:08x}", h as u32)
}

// ───────────────────────── markdown ─────────────────────────

/// Markdown → HTML. Formules worden MathML (geen JavaScript nodig), koppen krijgen een id.
fn markdown(src: &str) -> String {
    let mut opties = Options::empty();
    opties.insert(Options::ENABLE_TABLES);
    opties.insert(Options::ENABLE_FOOTNOTES);
    opties.insert(Options::ENABLE_STRIKETHROUGH);
    opties.insert(Options::ENABLE_MATH);
    opties.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    let mut events: Vec<Event> = Vec::new();
    let mut in_kop: Option<(HeadingLevel, usize)> = None;
    let mut koptekst = String::new();
    for ev in Parser::new_ext(src, opties) {
        match ev {
            Event::InlineMath(m) => events.push(Event::InlineHtml(CowStr::from(mathml(&m, false)))),
            Event::DisplayMath(m) => events.push(Event::Html(CowStr::from(mathml(&m, true)))),
            Event::Start(Tag::Heading { level, .. }) => {
                in_kop = Some((level, events.len()));
                koptekst.clear();
                events.push(ev);
            }
            Event::Text(ref t) if in_kop.is_some() => {
                koptekst.push_str(t);
                events.push(ev);
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((level, i)) = in_kop.take() {
                    events[i] = Event::Start(Tag::Heading {
                        level,
                        id: Some(CowStr::from(slugify(&koptekst))),
                        classes: vec![],
                        attrs: vec![],
                    });
                }
                events.push(ev);
            }
            e => events.push(e),
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

fn mathml(tex: &str, blok: bool) -> String {
    let stijl = if blok { latex2mathml::DisplayStyle::Block } else { latex2mathml::DisplayStyle::Inline };
    latex2mathml::latex_to_mathml(tex, stijl).unwrap_or_else(|_| format!("<code>{}</code>", esc(tex)))
}

/// Eén regel Markdown zonder omringende <p>.
fn md_inline(src: &str) -> String {
    let h = markdown(src);
    h.trim().trim_start_matches("<p>").trim_end_matches("</p>").to_string()
}

fn lees_frontmatter<T: for<'de> Deserialize<'de>>(pad: &Path) -> (T, String) {
    let src = fs::read_to_string(pad).unwrap_or_else(|e| panic!("{}: {e}", pad.display()));
    let rest = src.strip_prefix("+++\n").unwrap_or_else(|| panic!("{}: begint niet met +++", pad.display()));
    let (kop, body) = rest.split_once("\n+++\n").unwrap_or_else(|| panic!("{}: geen afsluitende +++", pad.display()));
    let kop: T = toml::from_str(kop).unwrap_or_else(|e| panic!("{}: {e}", pad.display()));
    (kop, body.to_string())
}

fn md_bestanden(map: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(map)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "md")).collect())
        .unwrap_or_default();
    v.sort();
    v
}

fn slug_van(pad: &Path) -> String {
    let stam = pad.file_stem().unwrap().to_string_lossy();
    // "01-p2000" → "p2000", "2026-12-08-over-deze-site" → "over-deze-site"
    let delen: Vec<&str> = stam.split('-').collect();
    let mut i = 0;
    while i < delen.len() - 1 && delen[i].chars().all(|c| c.is_ascii_digit()) {
        i += 1;
    }
    delen[i..].join("-")
}

// ───────────────────────── opmaak ─────────────────────────

struct Ctx<'a> {
    site: &'a Site,
    versies: BTreeMap<String, String>,
    domeinen: BTreeMap<String, Domein>,
}

impl Ctx<'_> {
    fn asset(&self, pad: &str) -> String {
        match self.versies.get(pad) {
            Some(v) => format!("/{pad}?v={v}"),
            None => format!("/{pad}"),
        }
    }
    fn domein_naam(&self, id: &str) -> String {
        self.domeinen.get(id).map(|d| d.naam.clone()).unwrap_or_else(|| id.to_string())
    }
}

struct Meta<'a> {
    pad: &'a str, // "/cv/"
    titel: String,
    beschrijving: String,
    scene: &'a str,
    soort: &'a str, // og:type
    jsonld: Vec<String>,
    extra_js: &'a [&'a str],
    /// Eigen og:image (bestandsnaam in /img/); SVG valt terug op og.png omdat voorbeelden dat niet tonen.
    beeld: Option<&'a str>,
}

const NAV: [(&str, &str); 5] =
    [("/cv/", "Cv"), ("/projecten/", "Projecten"), ("/publicaties/", "Publicaties"), ("/blog/", "Blog"), ("/lab/", "Lab")];

fn pagina(c: &Ctx, m: &Meta, inhoud: &str) -> String {
    let s = c.site;
    let canoniek = format!("{}{}", s.url, m.pad);
    let mut nav = String::new();
    for (href, naam) in NAV {
        let huidig = if m.pad.starts_with(href) { " aria-current=\"page\"" } else { "" };
        let _ = write!(nav, "<li><a href=\"{href}\"{huidig}>{naam}</a></li>");
    }
    let mut ld = vec![persoon_jsonld(s)];
    ld.extend(m.jsonld.iter().cloned());
    let jsonld = ld.iter().map(|j| format!("<script type=\"application/ld+json\">{j}</script>")).collect::<String>();
    let extra = m.extra_js.iter().map(|j| format!("<script type=\"module\" src=\"{}\"></script>", c.asset(j))).collect::<String>();
    format!(
        r##"<!doctype html>
<html lang="nl">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{titel}</title>
<meta name="description" content="{beschrijving}">
<meta name="author" content="{naam}">
<link rel="canonical" href="{canoniek}">
<meta property="og:type" content="{soort}">
<meta property="og:title" content="{titel}">
<meta property="og:description" content="{beschrijving}">
<meta property="og:url" content="{canoniek}">
<meta property="og:image" content="{url}/img/{og}">
<meta property="og:locale" content="nl_NL">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#07090c">
<link rel="icon" href="/img/favicon.svg" type="image/svg+xml">
<link rel="alternate" type="application/atom+xml" title="Engineering notes van {naam}" href="/blog/feed.xml">
<link rel="stylesheet" href="{css}">
{jsonld}
</head>
<body data-scene="{scene}">
<a class="skip" href="#inhoud">Naar de inhoud</a>
<canvas id="effect" aria-hidden="true"></canvas>
<header class="kop">
  <a class="merk" href="/" aria-label="{naam}, home"><span class="merk-ph">PH</span><span class="merk-naam">{naam}</span></a>
  <nav aria-label="Hoofdmenu"><ul>{nav}</ul></nav>
  <div class="knoppen" hidden>
    <button type="button" data-actie="showcase" title="Showcase-modus (S)"><span>Showcase</span><kbd>S</kbd></button>
    <button type="button" data-actie="inspector" title="System Inspector (I)"><span>Inspector</span><kbd>I</kbd></button>
  </div>
</header>
<main id="inhoud">
{inhoud}
</main>
<footer class="voet" data-scene="sterren">
  <div class="voet-in">
    <p><strong>{naam}</strong> · {titel_kort} · {woonplaats}</p>
    <p><a href="mailto:{email}">{email}</a> · <a href="{linkedin}" rel="me">LinkedIn</a> · <a href="{github}" rel="me">GitHub</a> · <a href="/blog/feed.xml">Atom-feed</a> · <a href="/cv/">Cv</a></p>
    <p class="klein">Statische HTML uit een eigen Rust-generator, effecten in WebGL2 en Rust/WebAssembly. Eigen, privacyvriendelijke statistiek: een anonieme bezoekers-ID in je browser, geen cookies en geen externe partijen (DNT/GPC wordt gerespecteerd). Druk <kbd>S</kbd> voor de showcase of <kbd>I</kbd> voor de inspector.</p>
  </div>
</footer>
<script type="module" src="{app}"></script>
<script type="module" src="{analyse}"></script>
{extra}
</body>
</html>
"##,
        titel = esc(&m.titel),
        beschrijving = esc(&m.beschrijving),
        naam = esc(&s.naam),
        url = s.url,
        soort = m.soort,
        og = m.beeld.filter(|b| !b.ends_with(".svg")).unwrap_or("og.png"),
        css = c.asset("css/site.css"),
        app = c.asset("js/app.js"),
        analyse = c.asset("js/analyse.js"),
        scene = m.scene,
        titel_kort = esc(&s.titel),
        woonplaats = esc(&s.woonplaats),
        email = esc(&s.email),
        linkedin = s.linkedin,
        github = s.github,
    )
}

fn persoon_jsonld(s: &Site) -> String {
    format!(
        r#"{{"@context":"https://schema.org","@type":"Person","@id":"{url}/#patrick","name":{naam},"jobTitle":{titel},"description":{tagline},"email":"mailto:{email}","url":"{url}/","address":{{"@type":"PostalAddress","addressLocality":"Sneek","addressCountry":"NL"}},"alumniOf":[{{"@type":"CollegeOrUniversity","name":"Hogeschool van Amsterdam"}},{{"@type":"EducationalOrganization","name":"Nova College"}}],"knowsAbout":["Systeemarchitectuur","Embedded systems","Rust","WebAssembly","Requirements engineering","Netwerken","MQTT","Zenoh","RabbitMQ","LoRa","Bluetooth Low Energy","Digitale signaalverwerking"],"knowsLanguage":["nl","en"],"sameAs":["{linkedin}","{github}"]{beeld}}}"#,
        url = s.url,
        naam = json(&s.naam),
        titel = json(&format!("{} | {}", s.titel, s.ondertitel)),
        tagline = json(&s.tagline),
        email = s.email,
        linkedin = s.linkedin,
        github = s.github,
        beeld = s.portret.as_ref().map(|b| format!(r#","image":"{}/img/{}""#, s.url, b)).unwrap_or_default(),
    )
}

fn chips(tags: &[String]) -> String {
    let mut o = String::from("<ul class=\"chips\">");
    for t in tags {
        let _ = write!(o, "<li>{}</li>", esc(t));
    }
    o.push_str("</ul>");
    o
}

fn projectkaart(c: &Ctx, p: &Project) -> String {
    let beeld = p
        .kop
        .afbeelding
        .as_ref()
        .map(|a| format!("<img src=\"/img/{a}\" alt=\"{}\" loading=\"lazy\" width=\"640\" height=\"360\">", esc(&alt_tekst(&p.kop))))
        .unwrap_or_else(|| {
            let regels: String = p.kop.stack.iter().take(5).map(|s| format!("<span>{}</span>", esc(s))).collect();
            format!("<div class=\"kaart-schema\" aria-hidden=\"true\">{regels}</div>")
        });
    let domeinen = p.kop.domeinen.iter().map(|d| c.domein_naam(d)).collect::<Vec<_>>().join(" · ");
    format!(
        r#"<article class="kaart project" data-scene="{scene}">
  {beeld}
  <div class="kaart-in">
    <p class="meta">{domeinen}</p>
    <h3><a href="/projecten/{slug}/">{titel}</a></h3>
    <p>{kort}</p>
    <p class="meta status">{status}</p>
  </div>
</article>"#,
        scene = p.kop.scene,
        slug = p.slug,
        titel = esc(&p.kop.titel),
        kort = esc(&p.kop.kort),
        status = esc(&p.kop.status),
    )
}

fn citatie(p: &Publicatie) -> String {
    format!(
        "{} ({}). <cite>{}</cite>. {}, {}, {}. {}.",
        esc(&p.auteurs.join(", ")),
        p.jaar,
        esc(&p.titel),
        esc(&p.tijdschrift),
        p.deel,
        p.artikel,
        esc(&p.conferentie)
    )
}

fn postlijst(posts: &[Post], max: usize) -> String {
    if posts.is_empty() {
        return "<p>Binnenkort de eerste notities.</p>".into();
    }
    let mut o = String::from("<ol class=\"posts\">");
    for p in posts.iter().take(max) {
        let _ = write!(
            o,
            r#"<li><article{klasse}><div><p class="meta"><time datetime="{d}">{dl}</time> · {lt} min lezen</p><h3><a href="/blog/{slug}/">{t}</a></h3><p>{s}</p></div>{beeld}</article></li>"#,
            klasse = if p.kop.afbeelding.is_some() { " class=\"met-beeld\"" } else { "" },
            beeld = p
                .kop
                .afbeelding
                .as_ref()
                .map(|a| format!("<a class=\"post-beeld\" href=\"/blog/{}/\" tabindex=\"-1\" aria-hidden=\"true\"><img src=\"/img/{a}\" alt=\"\" loading=\"lazy\" width=\"320\" height=\"180\"></a>", p.slug))
                .unwrap_or_default(),
            d = p.kop.datum,
            dl = datum_lang(&p.kop.datum),
            lt = p.leestijd,
            slug = p.slug,
            t = esc(&p.kop.titel),
            s = esc(&p.kop.samenvatting)
        );
    }
    o.push_str("</ol>");
    o
}

// ───────────────────────── pagina's ─────────────────────────

fn home(c: &Ctx, cv: &Cv, projecten: &[Project], posts: &[Post]) -> String {
    let s = c.site;
    let profiel: String = s.profiel.trim().split("\n\n").map(|p| format!("<p>{}</p>", esc(p.trim()))).collect();
    let mut pijlers = String::new();
    for d in s.domein.iter().filter(|d| d.pijler) {
        let _ = write!(
            pijlers,
            r#"<li class="pijler" data-scene="{sc}"><a href="/cv/?domein={id}"><h3>{n}</h3><p>{t}</p><span class="meta">Bekijk in het cv →</span></a></li>"#,
            sc = d.scene,
            id = d.id,
            n = esc(&d.naam),
            t = esc(&d.tekst)
        );
    }
    let uitgelicht: String = projecten.iter().take(4).map(|p| projectkaart(c, p)).collect();
    let huidig = &cv.werk[0];
    let mut cv_kort_werk = String::new();
    for w in &cv.werk {
        let proj_link = w
            .project
            .as_ref()
            .map(|p| format!(r#" <a class="meta" href="/projecten/{p}/">Project →</a>"#))
            .unwrap_or_default();
        let _ = write!(
            cv_kort_werk,
            r#"<li><span class="meta cv-kort-tijd">{t}</span><div><strong>{rol}</strong> <span class="meta">· {org}, {plaats}</span>{proj_link}</div></li>"#,
            t = esc(&periode(w)),
            rol = esc(&w.rol),
            org = esc(&w.organisatie),
            plaats = esc(&w.plaats),
        );
    }
    let mut cv_kort_opl = String::new();
    for o in &cv.opleiding {
        let _ = write!(
            cv_kort_opl,
            "<li><strong>{}</strong> <span class=\"meta\">· {} ({})</span></li>",
            esc(&o.naam),
            esc(&o.instelling),
            esc(&o.periode),
        );
    }
    let mut cv_kort_kwal = String::new();
    for k in &cv.kwalificaties {
        let _ = write!(cv_kort_kwal, "<li>{}</li>", esc(k));
    }
    let mut cv_kort_skills = String::new();
    for v in &cv.vaardigheid {
        let naam = v.naam.clone().unwrap_or_else(|| c.domein_naam(&v.domein));
        let top: Vec<String> = v.items.iter().take(5).cloned().collect();
        let _ = write!(
            cv_kort_skills,
            "<div class=\"cv-kort-groep\"><h4>{}</h4>{}</div>",
            esc(&naam),
            chips(&top),
        );
    }
    let inhoud = format!(
        r##"<section class="hero" data-scene="raster" aria-labelledby="hero-titel">
  <p class="meta hero-meta"><span class="led"></span> Open voor een nieuwe uitdaging in Friesland en omstreken · {woonplaats}</p>
  <h1 id="hero-titel">{naam}</h1>
  <p class="hero-titel">{titel} <span>| {ondertitel}</span></p>
  <p class="hero-tag">{tagline}</p>
  {kern}
  <p class="cta"><a class="knop primair" href="/cv/">Bekijk mijn cv</a> <a class="knop" href="/projecten/">Projecten</a> <a class="knop" href="/lab/">Lab</a> <a class="knop" href="{linkedin}" rel="me">LinkedIn</a> <a class="knop" href="{github}" rel="me">GitHub</a> <a class="knop" href="mailto:{email}">Mail mij</a></p>
  <p class="meta nu">Nu: {rol} bij {org}</p>
</section>

<section class="blok" data-scene="netwerk" aria-labelledby="profiel">
  <div class="paneel">
    <h2 id="profiel">Profiel</h2>
    {portret}{profiel}
    {citaat_blok}
    <p class="meta profiel-links"><a href="/cv/#wie-ik-ben">Wie ik ben &amp; werkwijze →</a> · <a href="/cv/#oplossingen">Oplossingen die ik graag aanga →</a> · <a href="/cv/#cv-projecten">Alle {aantal_proj} projecten in mijn CV →</a></p>
  </div>
</section>

<section class="blok" data-scene="netwerk" aria-labelledby="pijlers">
  <h2 id="pijlers" class="paneel-titel">Waar ik sterk in ben</h2>
  <ul class="pijlers">{pijlers}</ul>
</section>

<section class="blok" data-scene="raster" aria-labelledby="cv-kort">
  <div class="paneel">
    <h2 id="cv-kort">Curriculum Vitae in het kort</h2>
    <ol class="cv-kort-lijst">{cv_kort_werk}</ol>
    <div class="cv-kort-grid">
      <div>
        <h3>Opleiding &amp; kwalificaties</h3>
        <ul class="cv-kort-sub">{cv_kort_opl}</ul>
        <ul class="cv-kort-sub">{cv_kort_kwal}</ul>
      </div>
      <div>
        <h3>Kernvaardigheden</h3>
        {cv_kort_skills}
      </div>
    </div>
    <p class="cta" style="margin-top: 1.2rem;">
      <a class="knop primair" href="/cv/">Volledig interactief CV &amp; PDF-print →</a>
      <a class="knop" href="/publicaties/">Publicatie (CERN CHEP)</a>
      <a class="knop" href="/lab/">Interactief Lab (FLEX / IK / SLAM / taxonomie)</a>
    </p>
  </div>
</section>

<section class="blok" data-scene="waterval" aria-labelledby="projecten">
  <h2 id="projecten" class="paneel-titel">Uitgelichte projecten</h2>
  <div class="raster-kaarten">{uitgelicht}</div>
  <p class="meer"><a href="/projecten/">Alle {aantal_proj} projecten bekijken →</a></p>
</section>

<section class="blok" data-scene="golven" aria-labelledby="publicatie">
  <div class="paneel">
    <h2 id="publicatie">Publicatie</h2>
    <p class="citatie">{citatie} <a href="https://doi.org/{doi}">doi:{doi}</a></p>
    <p>{bijdrage}</p>
  </div>
</section>

<section class="blok" data-scene="sterren" aria-labelledby="notities">
  <div class="paneel">
    <h2 id="notities">Engineering notes</h2>
    {posts}
    <p class="meer"><a href="/blog/">Alle notities →</a></p>
  </div>
</section>

<section class="blok" data-scene="sterren" aria-labelledby="links">
  <div class="paneel">
    <h2 id="links">Directe links, live demo's &amp; profielen</h2>
    <div class="links-grid">
      <div class="links-kolom">
        <h3>Live demo's &amp; eigen diensten</h3>
        <ul>
          <li><a href="https://p2000.barfu.nl/" target="_blank" rel="noopener">p2000.barfu.nl</a> <span class="meta">P2000 realtime</span></li>
          <li><a href="https://kaartpraat.nl/" target="_blank" rel="noopener">kaartpraat.nl</a> <span class="meta">Kaartpraat</span></li>
          <li><a href="https://barfu.nl/" target="_blank" rel="noopener">barfu.nl</a> <span class="meta">Visuals &amp; Beatbaan</span></li>
          <li><a href="https://escalatieplanner.nl/" target="_blank" rel="noopener">escalatieplanner.nl</a> <span class="meta">EscalatiePlanner</span></li>
          <li><a href="/lab/">/lab/</a> <span class="meta">FLEX, IK, robotica, taxonomie &amp; veld</span></li>
        </ul>
      </div>
      <div class="links-kolom">
        <h3>CV, publicatie &amp; schrijven</h3>
        <ul>
          <li><a href="/cv/">/cv/</a> <span class="meta">Volledig interactief CV</span></li>
          <li><a href="/projecten/">/projecten/</a> <span class="meta">Alle projecten</span></li>
          <li><a href="/publicaties/">/publicaties/</a> <span class="meta">CERN ALICE publicatie</span></li>
          <li><a href="https://doi.org/10.1051/epjconf/202024504023" target="_blank" rel="noopener">doi.org/10.1051/…</a> <span class="meta">EPJ Web of Conf.</span></li>
          <li><a href="/blog/">/blog/</a> <span class="meta">Engineering notes</span></li>
          <li><a href="/blog/feed.xml">/blog/feed.xml</a> <span class="meta">Atom-feed</span></li>
        </ul>
      </div>
      <div class="links-kolom">
        <h3>Code &amp; profielen (publiek)</h3>
        <ul>
          <li><a href="https://www.linkedin.com/in/p-hendriks" target="_blank" rel="me noopener">linkedin.com/in/p-hendriks</a></li>
          <li><a href="https://github.com/phendriksnl" target="_blank" rel="me noopener">github.com/phendriksnl</a></li>
          <li><a href="https://github.com/phendriksnl/p2000" target="_blank" rel="noopener">github.com/phendriksnl/p2000</a></li>
          <li><a href="https://github.com/phendriksnl/ledblok" target="_blank" rel="noopener">github.com/phendriksnl/ledblok</a></li>
          <li><a href="https://github.com/phendriksnl/meshbrug" target="_blank" rel="noopener">github.com/phendriksnl/meshbrug</a></li>
          <li><a href="https://github.com/phendriksnl/hendriks-pm" target="_blank" rel="noopener">github.com/phendriksnl/hendriks-pm</a></li>
        </ul>
      </div>
    </div>
  </div>
</section>

<section class="blok" data-scene="sterren" aria-labelledby="contact" id="contact-blok">
  <div class="paneel contact">
    <h2 id="contact">Contact</h2>
    <p>Op zoek naar iemand die het geheel overziet en het daarna ook bouwt? Ik hoor graag van je.</p>
    <p class="groot"><a href="mailto:{email}">{email}</a></p>
    <p class="cta"><a class="knop" href="{linkedin}" rel="me">LinkedIn: in/p-hendriks</a> <a class="knop" href="{github}" rel="me">GitHub: phendriksnl</a></p>
    <p class="meta">{woonplaats}</p>
  </div>
</section>"##,
        woonplaats = esc(&s.woonplaats),
        naam = esc(&s.naam),
        portret = s.portret.as_ref().map(|b| format!(r#"<img class="portret" src="/img/{b}" alt="Portretfoto van {}" width="400" height="400">"#, esc(&s.naam))).unwrap_or_default(),
        titel = esc(&s.titel),
        ondertitel = esc(&s.ondertitel),
        tagline = esc(&s.tagline),
        kern = chips(&s.kernwoorden),
        email = esc(&s.email),
        rol = esc(&huidig.rol),
        org = esc(&huidig.organisatie),
        citatie = citatie(&cv.publicatie),
        doi = cv.publicatie.doi,
        bijdrage = esc(&cv.publicatie.bijdrage),
        posts = postlijst(posts, 3),
        linkedin = s.linkedin,
        github = s.github,
        aantal_proj = projecten.len(),
        citaat_blok = if cv.persoon.citaat.is_empty() {
            String::new()
        } else {
            format!(r#"<blockquote class="cv-citaat">“{}”</blockquote>"#, esc(&cv.persoon.citaat))
        },
    );
    pagina(
        c,
        &Meta {
            pad: "/",
            titel: format!("{} | {}", s.naam, s.titel),
            beschrijving: s.tagline.clone(),
            scene: "raster",
            soort: "profile",
            jsonld: vec![format!(
                r#"{{"@context":"https://schema.org","@type":"WebSite","name":{},"url":"{}/","inLanguage":"nl"}}"#,
                json(&s.naam),
                s.url
            )],
            extra_js: &[],
            beeld: None,
        },
        &inhoud,
    )
}

fn cv_pagina(c: &Ctx, cv: &Cv, projecten: &[Project]) -> String {
    let s = c.site;
    let mut filters = String::from(r#"<button type="button" class="filter" data-domein="" aria-pressed="true">Alles</button>"#);
    for d in &s.domein {
        let _ = write!(filters, r#"<button type="button" class="filter" data-domein="{}" aria-pressed="false">{}</button>"#, d.id, esc(&d.naam));
    }

    let proj_by_slug: BTreeMap<&str, &Project> = projecten.iter().map(|p| (p.slug.as_str(), p)).collect();

    let citaat_html = if cv.persoon.citaat.is_empty() {
        String::new()
    } else {
        format!(r#"<blockquote class="cv-citaat">“{}”</blockquote>"#, esc(&cv.persoon.citaat))
    };
    let persoon_intro: String = cv
        .persoon
        .intro
        .trim()
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .map(|p| format!("<p>{}</p>", esc(p.trim())))
        .collect();
    let mut kenmerken_html = String::new();
    for k in &cv.persoon.kenmerk {
        let _ = write!(
            kenmerken_html,
            r#"<article class="persoon-kaart"><h3>{}</h3><p>{}</p></article>"#,
            esc(&k.titel),
            esc(&k.tekst),
        );
    }

    let mut oplossingen_html = String::new();
    for o in &cv.oplossing {
        let dom_naam = c.domein_naam(&o.domein);
        let sc = c.domeinen.get(&o.domein).map(|d| d.scene.as_str()).unwrap_or("netwerk");
        let mut plinks = String::new();
        for slug in &o.projecten {
            if let Some(p) = proj_by_slug.get(slug.as_str()) {
                let kort_titel = p.kop.titel.split(':').next().unwrap_or(&p.kop.titel).trim();
                let _ = write!(
                    plinks,
                    r#"<a href="/projecten/{}/">{} →</a>"#,
                    p.slug,
                    esc(kort_titel),
                );
            }
        }
        let _ = write!(
            oplossingen_html,
            r#"<article class="oplossing-kaart" data-domeinen="{dom}" data-scene="{sc}">
  <p class="meta oplossing-dom">{dom_naam}</p>
  <h3>{titel}</h3>
  <p class="oplossing-vraag"><strong>Vraagstuk:</strong> {vraagstuk}</p>
  <p><strong>Hoe ik het aanpak:</strong> {aanpak}</p>
  <div class="oplossing-links">{plinks}</div>
</article>"#,
            dom = esc(&o.domein),
            sc = sc,
            dom_naam = esc(&dom_naam),
            titel = esc(&o.titel),
            vraagstuk = esc(&o.vraagstuk),
            aanpak = esc(&o.aanpak),
            plinks = plinks,
        );
    }

    let mut werk = String::new();
    for w in &cv.werk {
        let tijd = match (&w.van, &w.tot) {
            (Some(v), _) => format!("<time datetime=\"{v}\">{}</time>", esc(&periode(w))),
            _ => esc(&periode(w)),
        };
        let punten = if w.punten.is_empty() {
            String::new()
        } else {
            format!("<ul class=\"punten\">{}</ul>", w.punten.iter().map(|p| format!("<li>{}</li>", md_inline(p))).collect::<String>())
        };
        let project = w
            .project
            .as_ref()
            .map(|p| format!("<p class=\"meta\"><a href=\"/projecten/{p}/\">Lees meer over dit project →</a></p>"))
            .unwrap_or_default();
        let domeinen = w.domeinen.iter().map(|d| c.domein_naam(d)).collect::<Vec<_>>().join(" · ");
        let _ = write!(
            werk,
            r#"<li class="item" data-domeinen="{dom}" data-scene="{sc}">
  <div class="item-tijd meta">{tijd}</div>
  <div class="item-in">
    <h3>{rol}</h3>
    <p class="org">{org} · {plaats}</p>
    <p>{tekst}</p>{punten}
    {chips}
    <p class="meta domeinen">{domeinen}</p>{project}
  </div>
</li>"#,
            dom = w.domeinen.join(" "),
            sc = c.domeinen.get(&w.domeinen[0]).map(|d| d.scene.as_str()).unwrap_or("raster"),
            rol = esc(&w.rol),
            org = esc(&w.organisatie),
            plaats = esc(&w.plaats),
            tekst = esc(&w.tekst),
            chips = chips(&w.tags),
        );
    }

    let mut cv_projecten_html = String::new();
    for p in projecten {
        let domeinen_str = p.kop.domeinen.join(" ");
        let domeinen_label = p.kop.domeinen.iter().map(|d| c.domein_naam(d)).collect::<Vec<_>>().join(" · ");
        let top_stack: Vec<String> = p.kop.stack.iter().take(5).cloned().collect();
        let ext_link = p
            .kop
            .url
            .as_ref()
            .map(|u| {
                let label = u.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');
                format!(r#"<a href="{}" target="_blank" rel="noopener">{} ↗</a>"#, esc(u), esc(label))
            })
            .unwrap_or_default();
        let status_lc = p.kop.status.to_lowercase();
        let status_cls = if status_lc.contains("productie") || status_lc.contains("live") || status_lc.contains("actief") {
            "status-actief"
        } else if status_lc.contains("r&d") || status_lc.contains("ontwerp") {
            "status-rd"
        } else {
            "status-afgerond"
        };
        let _ = write!(
            cv_projecten_html,
            r#"<article class="cv-proj-kaart" data-domeinen="{dom}" data-scene="{sc}">
  <div class="cv-proj-kop">
    <span class="cv-status {status_cls}">{status}</span>
    <span class="meta">{dom_label}</span>
  </div>
  <h3><a href="/projecten/{slug}/">{titel}</a></h3>
  <p>{kort}</p>
  {stack}
  <div class="cv-proj-links">
    <a href="/projecten/{slug}/">Projectbeschrijving →</a>
    {ext_link}
  </div>
</article>"#,
            dom = esc(&domeinen_str),
            sc = p.kop.scene,
            status_cls = status_cls,
            status = esc(&p.kop.status),
            dom_label = esc(&domeinen_label),
            slug = p.slug,
            titel = esc(&p.kop.titel),
            kort = esc(&p.kop.kort),
            stack = chips(&top_stack),
            ext_link = ext_link,
        );
    }

    let mut opleiding = String::new();
    for o in &cv.opleiding {
        let _ = write!(
            opleiding,
            "<li><h3>{}</h3><p class=\"org\">{} · <span class=\"meta\">{}</span></p>{}</li>",
            esc(&o.naam),
            esc(&o.instelling),
            esc(&o.periode),
            o.tekst.as_ref().map(|t| format!("<p>{}</p>", esc(t))).unwrap_or_default()
        );
    }
    let mut vaardig = String::new();
    for v in &cv.vaardigheid {
        let naam = v.naam.clone().unwrap_or_else(|| c.domein_naam(&v.domein));
        let _ = write!(
            vaardig,
            "<div class=\"vaardig\"><h3>{}</h3><ul>{}</ul></div>",
            esc(&naam),
            v.items.iter().map(|i| format!("<li>{}</li>", esc(i))).collect::<String>()
        );
    }
    let li = |v: &[String]| v.iter().map(|i| format!("<li>{}</li>", esc(i))).collect::<String>();
    let aantal_proj = projecten.len();
    let inhoud = format!(
        r##"<article class="cv" data-scene="raster">
<header class="cv-kop paneel">
  {portret}<h1>{naam}</h1>
  <p class="hero-titel">{titel} <span>| {ondertitel}</span></p>
  <p>{tagline}</p>
  {citaat_html}
  <p class="meta"><a href="mailto:{email}">{email}</a> · {woonplaats} · <a href="{url}/">hendriks.pm</a> · <a href="{linkedin}" rel="me">linkedin.com/in/p-hendriks</a> · <a href="{github}" rel="me">github.com/phendriksnl</a></p>
  <p class="cv-acties" hidden><button type="button" class="knop primair" data-actie="print">Opslaan als pdf / printen</button></p>
  <p class="cta cv-links">
    <a class="knop" href="/projecten/">Alle {aantal_proj} projecten</a>
    <a class="knop" href="/lab/">Interactief Lab</a>
  </p>
  <nav class="cv-nav" aria-label="Inhoud CV">
    <a href="#wie-ik-ben">Wie ik ben</a>
    <a href="#oplossingen">Oplossingen</a>
    <a href="#werk">Werkervaring</a>
    <a href="#cv-projecten">Alle projecten ({aantal_proj})</a>
    <a href="#opleiding">Opleiding</a>
    <a href="#vaardigheden">Techniek</a>
    <a href="#publicatie">Publicatie</a>
    <a href="#naast">Naast het werk</a>
  </nav>
</header>

<section class="paneel" aria-labelledby="wie-ik-ben" data-scene="netwerk">
  <h2 id="wie-ik-ben">Wie ik ben &amp; hoe ik werk</h2>
  <div class="persoon-intro">{persoon_intro}</div>
  <div class="persoon-grid">{kenmerken_html}</div>
</section>

<section class="paneel" aria-labelledby="oplossingen" data-scene="netwerk">
  <h2 id="oplossingen">Vraagstukken &amp; oplossingen die ik graag aanga</h2>
  <p class="meta">Van idee en hardware tot onderhoudbare architectuur — gekoppeld aan projecten die ik echt heb gebouwd.</p>
  <div class="oplossing-grid">{oplossingen_html}</div>
</section>

<section class="paneel" aria-labelledby="werk">
  <h2 id="werk">Werkervaring</h2>
  <div class="filters" role="group" aria-label="Filter op domein" hidden>{filters}</div>
  <p class="filter-uitleg meta" aria-live="polite"></p>
  <ol class="tijdlijn">{werk}</ol>
</section>

<section class="paneel" aria-labelledby="cv-projecten" data-scene="waterval">
  <h2 id="cv-projecten">Projecten &amp; eigen R&amp;D ({aantal_proj})</h2>
  <p class="meta">Compleet overzicht van productie-projecten, afgerond onderzoek, lopende bouwstenen en R&amp;D-verkenningen. De domeinfilters hierboven filteren deze lijst automatisch mee.</p>
  <div class="cv-proj-grid">{cv_projecten_html}</div>
</section>

<section class="paneel" aria-labelledby="opleiding" data-scene="golven">
  <h2 id="opleiding">Opleiding</h2>
  <ul class="opleiding">{opleiding}</ul>
  <h3>Aanvullend</h3>
  <ul>{kwal}</ul>
</section>

<section class="paneel" aria-labelledby="vaardigheden" data-scene="netwerk">
  <h2 id="vaardigheden">Techniek</h2>
  <div class="vaardigheden">{vaardig}</div>
</section>

<section class="paneel" aria-labelledby="publicatie" data-scene="golven">
  <h2 id="publicatie">Publicatie</h2>
  <p class="citatie">{citatie} <a href="https://doi.org/{doi}">doi:{doi}</a></p>
</section>

<section class="paneel" aria-labelledby="naast" data-scene="sterren">
  <h2 id="naast">Naast het werk</h2>
  <h3>Vrijwilligerswerk</h3>
  <ul>{vrij}</ul>
  <h3>Interesses</h3>
  {interesses}
</section>
</article>"##,
        naam = esc(&s.naam),
        portret = s.portret.as_ref().map(|b| format!(r#"<img class="portret" src="/img/{b}" alt="Portretfoto van {}" width="400" height="400">"#, esc(&s.naam))).unwrap_or_default(),
        titel = esc(&s.titel),
        ondertitel = esc(&s.ondertitel),
        tagline = esc(&s.tagline),
        citaat_html = citaat_html,
        email = esc(&s.email),
        woonplaats = esc(&s.woonplaats),
        url = s.url,
        aantal_proj = aantal_proj,
        persoon_intro = persoon_intro,
        kenmerken_html = kenmerken_html,
        oplossingen_html = oplossingen_html,
        cv_projecten_html = cv_projecten_html,
        kwal = li(&cv.kwalificaties),
        citatie = citatie(&cv.publicatie),
        doi = cv.publicatie.doi,
        vrij = li(&cv.nevenactiviteiten.vrijwilligerswerk),
        interesses = chips(&cv.nevenactiviteiten.interesses),
        linkedin = s.linkedin,
        github = s.github,
    );
    pagina(
        c,
        &Meta {
            pad: "/cv/",
            titel: format!("Cv | {}", s.naam),
            beschrijving: format!("Uitgebreid cv van {}, {}: wie ik ben, oplossingen die ik graag aanga, werkervaring, alle projecten, opleiding, techniek en publicatie.", s.naam, s.titel),
            scene: "raster",
            soort: "profile",
            jsonld: vec![],
            extra_js: &["js/cv.js"],
            beeld: None,
        },
        &inhoud,
    )
}

fn projecten_index(c: &Ctx, projecten: &[Project]) -> String {
    let kaarten: String = projecten.iter().map(|p| projectkaart(c, p)).collect();
    let inhoud = format!(
        r#"<section class="blok" data-scene="waterval"><div class="paneel"><h1>Projecten, R&amp;D &amp; showcase</h1><p>Van radiosignaal tot webinterface, van CERN-software tot de meterkast. Een selectie van werk en eigen projecten.</p></div><div class="raster-kaarten">{kaarten}</div></section>"#
    );
    pagina(
        c,
        &Meta {
            pad: "/projecten/",
            titel: format!("Projecten | {}", c.site.naam),
            beschrijving: "Projecten van Patrick Hendriks: P2000 FLEX-ontvanger, CERN Jiskefet, mySmartLock, homelab-infrastructuur en meer.".into(),
            scene: "waterval",
            soort: "website",
            jsonld: vec![],
            extra_js: &[],
            beeld: None,
        },
        &inhoud,
    )
}

fn project_pagina(c: &Ctx, p: &Project) -> String {
    let k = &p.kop;
    let beeld = k
        .afbeelding
        .as_ref()
        .map(|a| {
            let img = format!("<img src=\"/img/{a}\" alt=\"{}\" width=\"1280\" height=\"720\">", esc(&alt_tekst(k)));
            match &k.url {
                Some(u) => format!("<figure class=\"voorbeeld\"><a href=\"{u}\">{img}</a><figcaption>Live: <a href=\"{u}\">{u}</a></figcaption></figure>"),
                None => format!("<figure class=\"voorbeeld\">{img}</figure>"),
            }
        })
        .unwrap_or_default();
    let link = match (&k.url, &k.afbeelding) {
        (Some(u), None) => format!("<p class=\"cta\"><a class=\"knop primair\" href=\"{u}\">{}</a></p>", esc(u.trim_start_matches("https://"))),
        _ => String::new(),
    };
    let domeinen = k.domeinen.iter().map(|d| c.domein_naam(d)).collect::<Vec<_>>().join(" · ");
    let inhoud = format!(
        r#"<article class="artikel" data-scene="{scene}">
<header class="paneel">
  <p class="meta"><a href="/projecten/">Projecten</a> / {domeinen}</p>
  <h1>{titel}</h1>
  <p class="lead">{kort}</p>
  <dl class="feiten">
    <dt>Status</dt><dd>{status}</dd>
    {rol}
    <dt>Stack</dt><dd>{stack}</dd>
  </dl>
  {link}
</header>
{beeld}
<div class="paneel proza">{html}</div>
</article>"#,
        scene = k.scene,
        titel = esc(&k.titel),
        kort = esc(&k.kort),
        status = esc(&k.status),
        rol = k.rol.as_ref().map(|r| format!("<dt>Rol</dt><dd>{}</dd>", esc(r))).unwrap_or_default(),
        stack = chips(&k.stack),
        html = p.html,
    );
    pagina(
        c,
        &Meta {
            pad: &format!("/projecten/{}/", p.slug),
            titel: format!("{} | {}", k.titel, c.site.naam),
            beschrijving: k.kort.clone(),
            scene: &k.scene,
            soort: "article",
            jsonld: vec![format!(
                r#"{{"@context":"https://schema.org","@type":"CreativeWork","name":{},"description":{},"author":{{"@id":"{}/#patrick"}},"keywords":{}{}}}"#,
                json(&k.titel),
                json(&k.kort),
                c.site.url,
                json_lijst(&k.stack),
                beeld_ld(c, k.afbeelding.as_deref())
            )],
            extra_js: &[],
            beeld: k.afbeelding.as_deref(),
        },
        &inhoud,
    )
}

fn publicaties(c: &Ctx, cv: &Cv) -> String {
    let p = &cv.publicatie;
    let bib = format!(
        "@inproceedings{{teitsma2020jiskefet,\n  title     = {{{}}},\n  author    = {{{}}},\n  booktitle = {{{}}},\n  volume    = {{{}}},\n  pages     = {{{}}},\n  year      = {{{}}},\n  doi       = {{{}}}\n}}",
        p.titel,
        p.auteurs.join(" and "),
        p.tijdschrift,
        p.deel,
        p.artikel,
        p.jaar,
        p.doi
    );
    let inhoud = format!(
        r#"<article class="artikel" data-scene="golven">
<header class="paneel"><h1>Publicaties</h1><p class="lead">Wetenschappelijk werk uit de samenwerking tussen de Hogeschool van Amsterdam en CERN.</p></header>
<section class="paneel proza">
  <h2>{titel}</h2>
  <p class="citatie">{citatie}</p>
  <p class="cta"><a class="knop primair" href="https://doi.org/{doi}">Lees de publicatie (doi:{doi})</a></p>
  <h3>Mijn bijdrage</h3>
  <p>{bijdrage}</p>
  <p>Meer over de architectuur en de lessen voor software die tien jaar mee moet: <a href="/projecten/jiskefet/">Jiskefet</a>.</p>
  <h3>BibTeX</h3>
  <pre><code>{bib}</code></pre>
</section>
</article>"#,
        titel = esc(&p.titel),
        citatie = citatie(p),
        doi = p.doi,
        bijdrage = esc(&p.bijdrage),
        bib = esc(&bib),
    );
    pagina(
        c,
        &Meta {
            pad: "/publicaties/",
            titel: format!("Publicaties | {}", c.site.naam),
            beschrijving: format!("{} ({}, {}).", p.titel, p.tijdschrift, p.jaar),
            scene: "golven",
            soort: "website",
            jsonld: vec![format!(
                r#"{{"@context":"https://schema.org","@type":"ScholarlyArticle","headline":{},"author":[{}],"datePublished":"{}","isPartOf":{{"@type":"Periodical","name":{}}},"sameAs":"https://doi.org/{}"}}"#,
                json(&p.titel),
                p.auteurs.iter().map(|a| format!(r#"{{"@type":"Person","name":{}}}"#, json(a))).collect::<Vec<_>>().join(","),
                p.jaar,
                json(&p.tijdschrift),
                p.doi
            )],
            extra_js: &[],
            beeld: None,
        },
        &inhoud,
    )
}

fn blog_index(c: &Ctx, posts: &[Post]) -> String {
    let inhoud = format!(
        r#"<section class="blok" data-scene="sterren"><div class="paneel"><h1>Engineering notes</h1><p class="lead">Notities over Rust en WebAssembly, RF en FLEX, systeemarchitectuur, homelab en edge-infrastructuur, en lessen uit grote softwareprojecten.</p>{}<p class="meta"><a href="/blog/feed.xml">Volg via de Atom-feed</a></p></div></section>"#,
        postlijst(posts, usize::MAX)
    );
    pagina(
        c,
        &Meta {
            pad: "/blog/",
            titel: format!("Engineering notes | {}", c.site.naam),
            beschrijving: "Technische notities van Patrick Hendriks over Rust/WASM, RF, systeemarchitectuur en infrastructuur.".into(),
            scene: "sterren",
            soort: "website",
            jsonld: vec![],
            extra_js: &[],
            beeld: None,
        },
        &inhoud,
    )
}

fn post_pagina(c: &Ctx, p: &Post) -> String {
    let inhoud = format!(
        r#"<article class="artikel" data-scene="{scene}">
<header class="paneel">
  <p class="meta"><a href="/blog/">Engineering notes</a> · <time datetime="{d}">{dl}</time> · {lt} min lezen</p>
  <h1>{titel}</h1>
  <p class="lead">{sam}</p>
  {tags}
</header>
{beeld}
<div class="paneel proza">{html}</div>
</article>"#,
        beeld = p
            .kop
            .afbeelding
            .as_ref()
            .map(|a| format!("<figure class=\"voorbeeld\"><img src=\"/img/{a}\" alt=\"{}\" width=\"1280\" height=\"720\"></figure>", esc(&post_alt(&p.kop))))
            .unwrap_or_default(),
        scene = p.kop.scene,
        d = p.kop.datum,
        dl = datum_lang(&p.kop.datum),
        lt = p.leestijd,
        titel = esc(&p.kop.titel),
        sam = esc(&p.kop.samenvatting),
        tags = chips(&p.kop.tags),
        html = p.html,
    );
    pagina(
        c,
        &Meta {
            pad: &format!("/blog/{}/", p.slug),
            titel: format!("{} | {}", p.kop.titel, c.site.naam),
            beschrijving: p.kop.samenvatting.clone(),
            scene: &p.kop.scene,
            soort: "article",
            jsonld: vec![format!(
                r#"{{"@context":"https://schema.org","@type":"BlogPosting","headline":{},"description":{},"datePublished":"{}","inLanguage":"nl","author":{{"@id":"{}/#patrick"}},"keywords":{}{}}}"#,
                json(&p.kop.titel),
                json(&p.kop.samenvatting),
                p.kop.datum,
                c.site.url,
                json_lijst(&p.kop.tags),
                beeld_ld(c, p.kop.afbeelding.as_deref())
            )],
            extra_js: &[],
            beeld: p.kop.afbeelding.as_deref(),
        },
        &inhoud,
    )
}

fn lab_index(c: &Ctx) -> String {
    let inhoud = r#"<section class="blok" data-scene="waterval"><div class="paneel"><h1>Lab</h1><p class="lead">Kleine, werkende experimenten die in je browser draaien, met de uitleg erbij.</p>
<ul class="posts"><li><article><p class="meta">Rust · WebAssembly · DSP</p><h3><a href="/lab/flex/">FLEX-zender en -ontvanger</a></h3><p>Typ een P2000-achtig bericht, kies hoeveel ruis er op de lucht zit en kijk hoe de ontvanger het bericht uit de waterval terughaalt, inclusief foutcorrectie.</p></article></li>
<li><article><p class="meta">JavaScript · Canvas · Robotica</p><h3><a href="/lab/ik/">Inverse kinematica: CCD en FABRIK</a></h3><p>Sleep het doel en kijk hoe een robotarm het volgt. Vergelijk twee klassieke algoritmes naast elkaar, of loop ze stap voor stap door.</p></article></li>
<li><article><p class="meta">ROS 2 · Lidar · Radar · SLAM</p><h3><a href="/lab/robotica/">Robotica: lidar, radar, point clouds en SLAM</a></h3><p>Een robot die zelf een kaart maakt, een mmWave-radar met range-Doppler-kaart en een 3D point cloud die je met RANSAC en clustering tot objecten terugbrengt.</p></article></li>
<li><article><p class="meta">SVG · Layout · Datavisualisatie</p><h3><a href="/lab/taxonomie/">Taxonomie: een kennisboom als Tree of Life</a></h3><p>150 ideeën uit mijn airsoftprojecten als cirkelvormige stamboom in iTOL-stijl. Klik een tak om in te zoomen, zoek, en volg welke ideeën op elkaar wachten.</p></article></li>
<li><article><p class="meta">GNSS · LoRa · Airsoft</p><h3><a href="/lab/veld/">Veldlab: GPS-inmeten en LoRa-zendtijd</a></h3><p>Waarom langer meten maar tot een grens helpt (bias tegenover witte ruis, RTK), en hoeveel posities twintig spelers over LoRa kwijt kunnen binnen de duty cycle.</p></article></li></ul>
<p>Ook leuk: druk op <kbd>S</kbd> voor de showcase-modus met alle achtergrondeffecten, of op <kbd>I</kbd> voor de System Inspector.</p></div></section>"#;
    pagina(
        c,
        &Meta {
            pad: "/lab/",
            titel: format!("Lab | {}", c.site.naam),
            beschrijving: "Werkende experimenten van Patrick Hendriks: een FLEX-ontvanger in Rust/WebAssembly en inverse kinematica met CCD en FABRIK.".into(),
            scene: "waterval",
            soort: "website",
            jsonld: vec![],
            extra_js: &[],
            beeld: None,
        },
        inhoud,
    )
}

fn lab_flex(c: &Ctx) -> String {
    let inhoud = r##"<article class="artikel lab" data-scene="waterval">
<header class="paneel">
  <p class="meta"><a href="/lab/">Lab</a> / Rust · WebAssembly · DSP</p>
  <h1>FLEX-zender en -ontvanger in je browser</h1>
  <p class="lead">Een vereenvoudigde versie van het protocol waarmee P2000-alarmeringen worden verstuurd. De zender en de ontvanger zijn in Rust geschreven en draaien hier als WebAssembly (enkele tientallen kB, zonder externe bibliotheken).</p>
</header>
<section class="paneel" aria-labelledby="proef">
  <h2 id="proef">Proberen</h2>
  <form class="flex-form" id="flex-form">
    <label>Bericht <input type="text" id="flex-tekst" maxlength="120" value="P 1 BDH-01 Gebouwbrand Marktstraat Sneek 021131"></label>
    <label>Signaal/ruis <output id="flex-snr-uit">12 dB</output><input type="range" id="flex-snr" min="-4" max="24" step="1" value="12"></label>
    <label class="vink"><input type="checkbox" id="flex-burst"> Korte storing (burst) toevoegen</label>
    <button type="submit" class="knop primair">Uitzenden</button>
  </form>
  <div class="flex-scherm">
    <figure><canvas id="flex-waterval" width="512" height="240" aria-label="Waterval: het spectrum van −8 tot +8 kHz door de tijd"></canvas><figcaption>Waterval: −8 kHz … +8 kHz, tijd loopt naar beneden. De twee banen zijn de 0- en 1-toon; rechts een zwakke buurzender.</figcaption></figure>
    <figure><canvas id="flex-oog" width="256" height="240" aria-label="Zachte bits van het laatste blok"></canvas><figcaption>Zachte bits van het laatste blok: hoe verder van het midden, hoe zekerder.</figcaption></figure>
  </div>
  <p class="flex-uit" aria-live="polite"><span class="meta">Ontvangen:</span> <output id="flex-uit">–</output></p>
  <p class="meta" id="flex-status">Nog niets uitgezonden.</p>
  <noscript><p>Voor deze proef is JavaScript met WebAssembly nodig. De uitleg hieronder werkt ook zonder.</p></noscript>
</section>
<section class="paneel proza" aria-labelledby="hoe">
  <h2 id="hoe">Wat er gebeurt</h2>
  <ol>
    <li><strong>Codering.</strong> De tekst wordt 7-bit ASCII, drie tekens per codewoord van 21 databits. Een kopwoord vertelt hoe lang het bericht is.</li>
    <li><strong>Foutcorrectie.</strong> Elk codewoord krijgt 10 bits BCH(31,21)-pariteit met generatorpolynoom $g(x)=x^{10}+x^9+x^8+x^6+x^5+x^3+1$ en één even pariteitsbit. De ontvanger kan daarmee twee bitfouten per woord herstellen en drie fouten herkennen.</li>
    <li><strong>Interleaving.</strong> Per blok van acht woorden gaat eerst bit 31 van alle acht woorden de lucht in, dan bit 30, enzovoort. Een storing van zestien bits raakt zo elk woord hooguit twee keer: precies wat BCH nog kan repareren. Zet de storing aan en kijk naar de teller "hersteld".</li>
    <li><strong>Modulatie.</strong> 2-FSK op 1600 baud: een 1 is +4,8 kHz, een 0 is −4,8 kHz, als complex basisbandsignaal op 16 kHz. Daarna komt er ruis op met de gekozen signaal-ruisverhouding.</li>
    <li><strong>Ontvangst.</strong> Een FM-discriminator (het faseverschil tussen opeenvolgende samples) geeft de frequentie terug. De ontvanger probeert alle tien samplefasen, zoekt het 32-bit synchronisatiewoord met maximaal twee fouten en neemt de fase met het sterkste signaal.</li>
  </ol>
  <p>Het echte FLEX gebruikt daarnaast frames van 1,875 s, cycli, 4-FSK op 3200 baud en adresvelden voor de pagers. In de praktijk ontvangt een LilyGO T-Echo die signalen bij mij thuis; zie het <a href="/projecten/p2000/">P2000-project</a>.</p>
</section>
</article>"##;
    pagina(
        c,
        &Meta {
            pad: "/lab/flex/",
            titel: format!("FLEX-zender en -ontvanger in Rust/WASM | {}", c.site.naam),
            beschrijving: "Een vereenvoudigde FLEX/P2000-zender en -ontvanger in Rust en WebAssembly: 2-FSK, BCH(31,21), interleaving en ruis.".into(),
            scene: "waterval",
            soort: "article",
            jsonld: vec![],
            extra_js: &["js/lab-flex.js"],
            beeld: None,
        },
        &markdown_wiskunde(inhoud),
    )
}

/// Vervangt $…$ in een stuk HTML door MathML (voor de handgeschreven labpagina).
fn lab_ik(c: &Ctx) -> String {
    let uitleg = markdown(include_str!("../../inhoud/lab/ik.md"));
    let inhoud = format!(
        r##"<article class="artikel lab" data-scene="raster">
<header class="paneel">
  <p class="meta"><a href="/lab/">Lab</a> / Robotica · Algoritmes</p>
  <h1>Inverse kinematica: CCD en FABRIK</h1>
  <p class="lead">Hoe weet een robotarm welke hoeken zijn gewrichten moeten aannemen om een punt te raken? Sleep het doel en kijk hoe twee klassieke algoritmes het oplossen, naast elkaar of stap voor stap.</p>
</header>
<section class="paneel ik-paneel" aria-labelledby="proef" hidden>
  <h2 id="proef">Proberen</h2>
  <div class="ik-bediening">
    <label>Algoritme <select id="ik-algo"><option value="beide">Beide naast elkaar</option><option value="ccd">CCD</option><option value="fabrik">FABRIK</option></select></label>
    <label>Segmenten <output id="ik-segmenten-uit">4</output><input type="range" id="ik-segmenten" min="2" max="8" value="4"></label>
    <label>Max. iteraties <output id="ik-iter-uit">20</output><input type="range" id="ik-iter" min="1" max="50" value="20"></label>
    <label class="vink"><input type="checkbox" id="ik-stapmodus"> Stapmodus</label>
    <div class="ik-knoppen"><button type="button" class="knop primair" id="ik-stap" hidden>Volgende stap</button> <button type="button" class="knop" id="ik-ronde" hidden>Hele iteratie</button> <button type="button" class="knop" id="ik-reset">Arm terugzetten</button></div>
  </div>
  <canvas id="ik-doek" width="720" height="440" tabindex="0" aria-label="Robotarm met doel. Sleep of klik om het doel te verplaatsen, of gebruik de pijltjestoetsen."></canvas>
  <div class="ik-stats" id="ik-stats" aria-live="polite"></div>
  <p class="ik-uitleg" id="ik-uitleg"></p>
</section>
<noscript><section class="paneel"><p>Voor de interactieve arm is JavaScript nodig. De uitleg hieronder werkt ook zonder.</p></section></noscript>
<section class="paneel proza">
{uitleg}
</section>
</article>"##
    );
    pagina(
        c,
        &Meta {
            pad: "/lab/ik/",
            titel: format!("Inverse kinematica met CCD en FABRIK | {}", c.site.naam),
            beschrijving: "Interactieve uitleg van inverse kinematica: een robotarm in je browser, opgelost met CCD en FABRIK, naast elkaar of stap voor stap.".into(),
            scene: "raster",
            soort: "article",
            jsonld: vec![],
            extra_js: &["js/lab-ik.js"],
            beeld: None,
        },
        &inhoud,
    )
}

fn lab_robotica(c: &Ctx) -> String {
    const LIDAR: &str = r##"<div class="lab-widget" id="w-lidar">
  <div class="ik-bediening">
    <label>Odometriefout <output id="slam-odo-uit">60 %</output><input type="range" id="slam-odo" min="0" max="100" value="60"></label>
    <label>Lidarruis <output id="slam-ruis-uit">2 cm</output><input type="range" id="slam-ruis" min="0" max="8" value="2"></label>
    <label>Snelheid <select id="slam-snel"><option value="1">1×</option><option value="2" selected>2×</option><option value="4">4×</option></select></label>
    <label class="vink"><input type="checkbox" id="slam-icp" checked> Scan matching (ICP)</label>
    <div class="ik-knoppen"><button type="button" class="knop primair" id="slam-speel">Pauze</button> <button type="button" class="knop" id="slam-reset">Opnieuw</button></div>
  </div>
  <div class="duo">
    <figure><canvas id="slam-echt" width="600" height="360" aria-label="De werkelijke plattegrond met de robot en zijn lidarstralen"></canvas><figcaption>Werkelijkheid: muren, de robot (wit) en zijn lidar-scan.</figcaption></figure>
    <figure><canvas id="slam-kaart" width="600" height="360" aria-label="De kaart die de robot zelf opbouwt, met zijn geschatte route"></canvas><figcaption>Wat de robot weet: occupancy grid, geschatte route (oranje) en de echte route (gestippeld).</figcaption></figure>
  </div>
  <p class="ik-stats lab-stats" id="slam-stats" aria-live="off"></p>
</div>"##;
    const RADAR: &str = r##"<div class="lab-widget" id="w-radar">
  <div class="ik-bediening">
    <label>Bandbreedte <output id="radar-bw-uit">1 GHz</output><input type="range" id="radar-bw" min="0.5" max="4" step="0.1" value="1"></label>
    <label>Doel A: afstand <output id="radar-ra-uit">10 m</output><input type="range" id="radar-ra" min="0.5" max="40" step="0.05" value="10"></label>
    <label>Doel A: snelheid <output id="radar-va-uit">2 m/s</output><input type="range" id="radar-va" min="-12" max="12" step="0.1" value="2"></label>
    <label class="vink"><input type="checkbox" id="radar-tb"> Doel B</label>
    <label>Doel B: afstand <output id="radar-rb-uit">10,1 m</output><input type="range" id="radar-rb" min="0.5" max="40" step="0.05" value="10.1"></label>
    <label>Doel B: snelheid <output id="radar-vb-uit">2 m/s</output><input type="range" id="radar-vb" min="-12" max="12" step="0.1" value="2"></label>
  </div>
  <figure><canvas id="radar-chirp" width="720" height="170" aria-label="Frequentie van de zender en de echo door de tijd"></canvas><figcaption>Chirps: de zender (oranje) en de echo (blauwgroen). Het verschil is de beatfrequentie.</figcaption></figure>
  <figure><canvas id="radar-rd" width="720" height="300" aria-label="Range-Doppler-kaart: afstand horizontaal, snelheid verticaal"></canvas><figcaption>Range-Doppler-kaart uit 64 chirps van 256 samples (2D-FFT met Hann-venster). Positieve snelheid = van de radar af.</figcaption></figure>
  <div class="radar-info" id="radar-info" aria-live="polite"></div>
</div>"##;
    const WOLK: &str = r##"<div class="lab-widget" id="w-wolk">
  <div class="ik-bediening">
    <label class="vink"><input type="checkbox" id="wolk-voxel"> 1. Voxel-filter (10 cm)</label>
    <label class="vink"><input type="checkbox" id="wolk-grond"> 2. Grond eruit (RANSAC)</label>
    <label class="vink"><input type="checkbox" id="wolk-cluster"> 3. Clusteren</label>
  </div>
  <figure><canvas id="wolk-doek" width="720" height="420" tabindex="0" aria-label="3D point cloud van een 16-laags lidar; sleep om te draaien"></canvas><figcaption>Een 16-laags lidar (±15°, 0,4° stap) in een ruimte met een kist, een busje, een kast, een persoon en een ton. Kleur = hoogte.</figcaption></figure>
  <p class="ik-stats lab-stats" id="wolk-stats"></p>
</div>"##;
    let uitleg = markdown(include_str!("../../inhoud/lab/robotica.md"))
        .replace("<!--LIDAR-->", LIDAR)
        .replace("<!--RADAR-->", RADAR)
        .replace("<!--WOLK-->", WOLK);
    let inhoud = format!(
        r##"<article class="artikel lab" data-scene="netwerk">
<header class="paneel">
  <p class="meta"><a href="/lab/">Lab</a> / ROS 2 · Lidar · Radar · SLAM</p>
  <h1>Robotica: lidar, radar, point clouds en SLAM</h1>
  <p class="lead">Hoe een robot ziet, weet waar hij is en een kaart maakt. Met drie werkende visualisaties: een robot die zelf een kaart bouwt, een mmWave-radar en een 3D point cloud.</p>
</header>
<noscript><section class="paneel"><p>De visualisaties hebben JavaScript nodig; de uitleg werkt ook zonder.</p></section></noscript>
<section class="paneel proza robotica">
{uitleg}
</section>
</article>"##
    );
    pagina(
        c,
        &Meta {
            pad: "/lab/robotica/",
            titel: format!("Robotica: lidar, radar, point clouds en SLAM | {}", c.site.naam),
            beschrijving: "Interactieve uitleg over ROS 2, lidar, SLAM met ICP en occupancy grid, FMCW-mmWave-radar met range-Doppler-kaart en point-cloudverwerking met voxel-filter, RANSAC en clustering.".into(),
            scene: "netwerk",
            soort: "article",
            jsonld: vec![],
            extra_js: &["js/lab-slam.js", "js/lab-radar.js", "js/lab-wolk.js"],
            beeld: None,
        },
        &inhoud,
    )
}

fn lab_taxonomie(c: &Ctx) -> String {
    const TAX: &str = r##"<div class="lab-widget tax-widget" id="tax-paneel" hidden>
  <div class="ik-bediening">
    <label>Zoeken <input type="search" id="tax-zoek" placeholder="bijv. mesh, drone, SOS" autocomplete="off"></label>
    <label>Kleur <select id="tax-kleur"><option value="tak">per tak</option><option value="status">per status</option></select></label>
    <label class="vink"><input type="checkbox" id="tax-relaties"> Alle verbanden tonen</label>
    <div class="ik-knoppen"><button type="button" class="knop" id="tax-terug" disabled>↑ Uitzoomen</button></div>
  </div>
  <p class="tax-pad meta" id="tax-pad" aria-live="polite"></p>
  <div class="tax-duo">
    <svg id="tax-svg" viewBox="0 0 1000 1000" role="img" aria-label="Radiale boom van de airsoft kennis- en ideeënboom. Klik op een tak om in te zoomen."></svg>
    <aside class="tax-zij">
      <div class="tax-info" id="tax-info" aria-live="polite"></div>
      <p class="meta">Takken</p>
      <ul class="tax-legenda" id="tax-legenda"></ul>
    </aside>
  </div>
  <p class="ik-stats lab-stats tax-stats" id="tax-stats"></p>
</div>"##;
    let uitleg = markdown(include_str!("../../inhoud/lab/taxonomie.md")).replace("<!--TAX-->", TAX);
    let inhoud = format!(
        r##"<article class="artikel lab" data-scene="sterren">
<header class="paneel">
  <p class="meta"><a href="/lab/">Lab</a> / SVG · Layout · Datavisualisatie</p>
  <h1>Taxonomie: een kennisboom als Tree of Life</h1>
  <p class="lead">150 ideeën uit mijn airsoftprojecten als cirkelvormige stamboom. Klik een tak om in te zoomen, zoek, en volg de verbanden tussen ideeën.</p>
</header>
<noscript><section class="paneel"><p>De boom heeft JavaScript nodig; de uitleg werkt ook zonder.</p></section></noscript>
<section class="paneel proza robotica">
{uitleg}
</section>
</article>"##
    );
    pagina(
        c,
        &Meta {
            pad: "/lab/taxonomie/",
            titel: format!("Taxonomie: een kennisboom als Tree of Life | {}", c.site.naam),
            beschrijving: "Interactieve radiale boom (iTOL-stijl) van 150 ideeën uit SkirmTAK en de airsofthobby: inzoomen per tak, zoeken, status en afhankelijkheden, met uitleg over de layout.".into(),
            scene: "sterren",
            soort: "article",
            jsonld: vec![],
            extra_js: &["js/lab-taxonomie.js"],
            beeld: None,
        },
        &inhoud,
    )
}

fn lab_veld(c: &Ctx) -> String {
    const GPS: &str = r##"<div class="lab-widget" id="w-gps">
  <div class="ik-bediening">
    <label>Ontvanger <select id="gps-ontvanger"><option value="open">Telefoon, open veld</option><option value="bos">Telefoon, tussen bomen</option><option value="los">Losse GNSS-module (dual-band)</option><option value="rtk">RTK-fix</option></select></label>
    <label>Snelheid <select id="gps-snel"><option value="1">1×</option><option value="4" selected>4×</option><option value="15">15×</option></select></label>
    <div class="ik-knoppen"><button type="button" class="knop primair" id="gps-speel">Pauze</button> <button type="button" class="knop" id="gps-reset">Opnieuw meten</button></div>
  </div>
  <figure><canvas id="gps-doek" width="720" height="400" aria-label="Metingen rond de echte plek, met het lopende gemiddelde"></canvas><figcaption>Elke stip is één meting (1 per seconde). Wit kruis: de echte plek. Oranje: het gemiddelde tot nu toe.</figcaption></figure>
  <figure><canvas id="gps-grafiek" width="720" height="170" aria-label="Fout van het gemiddelde door de tijd"></canvas><figcaption>Hoe ver het gemiddelde ernaast zit, tegen de verwachting als alle ruis wit zou zijn.</figcaption></figure>
  <p class="ik-stats lab-stats" id="gps-stats" aria-live="off"></p>
</div>"##;
    const LORA: &str = r##"<div class="lab-widget" id="w-lora">
  <div class="ik-bediening">
    <label>Preset <select id="lora-preset"><option value="longfast">Meshtastic LongFast</option><option value="mediumfast">Meshtastic MediumFast</option><option value="shortfast">Meshtastic ShortFast</option><option value="meshcore">MeshCore EU (smal)</option><option value="eigen">Eigen instelling</option></select></label>
    <label>Spreading factor <output id="lora-sf-uit">SF11</output><input type="range" id="lora-sf" min="7" max="12" value="11"></label>
    <label>Bandbreedte <select id="lora-bw"><option value="62.5">62,5 kHz</option><option value="125">125 kHz</option><option value="250" selected>250 kHz</option></select></label>
    <label>Coding rate <select id="lora-cr"><option value="5" selected>4/5</option><option value="6">4/6</option><option value="7">4/7</option><option value="8">4/8</option></select></label>
    <label>Preambule <select id="lora-pre"><option value="8">8 symbolen</option><option value="16" selected>16 symbolen</option></select></label>
    <label>Bericht <output id="lora-pl-uit">40 B</output><input type="range" id="lora-pl" min="8" max="240" value="40"></label>
    <label>Duty cycle <select id="lora-dc"><option value="0.1">0,1%</option><option value="1" selected>1%</option><option value="10">10%</option></select></label>
    <label>Spelers <output id="lora-spelers-uit">20</output><input type="range" id="lora-spelers" min="1" max="60" value="20"></label>
    <label>Elke <output id="lora-int-uit">10 s</output><input type="range" id="lora-int" min="2" max="120" value="10"></label>
  </div>
  <div class="radar-info" id="lora-info" aria-live="polite"></div>
  <figure><canvas id="lora-doek" width="720" height="210" aria-label="Een minuut kanaal: elke rij is een speler, rood is een botsing"></canvas><figcaption>Een gesimuleerde minuut op het kanaal: elke rij is een speler, elk blokje een bericht. Rood = overlapt met een ander bericht.</figcaption></figure>
</div>"##;
    let uitleg = markdown(include_str!("../../inhoud/lab/veld.md")).replace("<!--GPS-->", GPS).replace("<!--LORA-->", LORA);
    let inhoud = format!(
        r##"<article class="artikel lab" data-scene="waterval">
<header class="paneel">
  <p class="meta"><a href="/lab/">Lab</a> / GNSS · LoRa · Airsoft</p>
  <h1>Veldlab: GPS-inmeten en LoRa-zendtijd</h1>
  <p class="lead">Waarom langer meten maar tot een grens helpt, en waarom twintig spelers op LoRa een rekensom is. Twee modellen uit het werk aan SkirmTAK en mijn velden.</p>
</header>
<noscript><section class="paneel"><p>De modellen hebben JavaScript nodig; de uitleg werkt ook zonder.</p></section></noscript>
<section class="paneel proza robotica">
{uitleg}
</section>
</article>"##
    );
    pagina(
        c,
        &Meta {
            pad: "/lab/veld/",
            titel: format!("Veldlab: GPS-inmeten en LoRa-zendtijd | {}", c.site.naam),
            beschrijving: "Interactief: GPS-ruis en bias middelen (σ/√N versus Gauss-Markov), RTK, en LoRa-zendtijd, duty cycle en ALOHA-botsingen voor een airsoftveld vol spelers.".into(),
            scene: "waterval",
            soort: "article",
            jsonld: vec![],
            extra_js: &["js/lab-veld.js"],
            beeld: None,
        },
        &inhoud,
    )
}

fn markdown_wiskunde(html: &str) -> String {
    let mut o = String::new();
    let mut rest = html;
    while let Some(i) = rest.find('$') {
        let Some(j) = rest[i + 1..].find('$') else { break };
        o.push_str(&rest[..i]);
        o.push_str(&mathml(&rest[i + 1..i + 1 + j], false));
        rest = &rest[i + 2 + j..];
    }
    o.push_str(rest);
    o
}

fn niet_gevonden(c: &Ctx) -> String {
    pagina(
        c,
        &Meta {
            pad: "/404.html",
            titel: format!("Niet gevonden | {}", c.site.naam),
            beschrijving: "Deze pagina bestaat niet.".into(),
            scene: "sterren",
            soort: "website",
            jsonld: vec![],
            extra_js: &[],
            beeld: None,
        },
        r#"<section class="blok" data-scene="sterren"><div class="paneel"><h1>404: geen signaal</h1><p class="lead">Op deze frequentie zendt niemand uit.</p><p class="cta"><a class="knop primair" href="/">Naar de start</a> <a class="knop" href="/cv/">Cv</a></p></div></section>"#,
    )
}

fn feed(c: &Ctx, posts: &[Post]) -> String {
    let s = c.site;
    let bijgewerkt = posts.first().map(|p| p.kop.datum.clone()).unwrap_or_else(|| "2026-12-08".into());
    let mut o = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="nl">
<title>Engineering notes van {naam}</title>
<link href="{url}/blog/"/>
<link rel="self" href="{url}/blog/feed.xml"/>
<id>{url}/blog/</id>
<updated>{bijgewerkt}T00:00:00Z</updated>
<author><name>{naam}</name></author>
"#,
        naam = esc(&s.naam),
        url = s.url
    );
    for p in posts {
        let _ = write!(
            o,
            "<entry><title>{t}</title><link href=\"{url}/blog/{slug}/\"/><id>{url}/blog/{slug}/</id><updated>{d}T00:00:00Z</updated><summary>{sam}</summary><content type=\"html\">{html}</content></entry>\n",
            t = esc(&p.kop.titel),
            url = s.url,
            slug = p.slug,
            d = p.kop.datum,
            sam = esc(&p.kop.samenvatting),
            html = esc(&p.html)
        );
    }
    o.push_str("</feed>\n");
    o
}

// ───────────────────────── schrijven ─────────────────────────

fn schrijf(dist: &Path, pad: &str, inhoud: &str) {
    let doel = if pad.ends_with('/') { dist.join(pad.trim_start_matches('/')).join("index.html") } else { dist.join(pad.trim_start_matches('/')) };
    fs::create_dir_all(doel.parent().unwrap()).unwrap();
    fs::write(&doel, inhoud).unwrap();
}

fn kopieer_map(van: &Path, naar: &Path) {
    fs::create_dir_all(naar).unwrap();
    for e in fs::read_dir(van).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            kopieer_map(&p, &naar.join(e.file_name()));
        } else {
            fs::copy(&p, naar.join(e.file_name())).unwrap();
        }
    }
}

fn alle_bestanden(map: &Path, basis: &Path, uit: &mut Vec<(String, u64)>) {
    for e in fs::read_dir(map).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            alle_bestanden(&p, basis, uit);
        } else {
            let rel = p.strip_prefix(basis).unwrap().to_string_lossy().replace('\\', "/");
            uit.push((rel, e.metadata().map(|m| m.len()).unwrap_or(0)));
        }
    }
}

fn main() {
    let wortel = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let inhoud = wortel.join("inhoud");
    let dist = wortel.join("dist");
    let site: Site = toml::from_str(&fs::read_to_string(inhoud.join("site.toml")).unwrap()).expect("site.toml");
    let cv: Cv = toml::from_str(&fs::read_to_string(inhoud.join("cv.toml")).unwrap()).expect("cv.toml");

    let projecten: Vec<Project> = md_bestanden(&inhoud.join("projecten"))
        .iter()
        .map(|p| {
            let (kop, body): (ProjectKop, String) = lees_frontmatter(p);
            Project { slug: slug_van(p), kop, html: markdown(&body) }
        })
        .collect();
    let mut posts: Vec<Post> = md_bestanden(&inhoud.join("blog"))
        .iter()
        .map(|p| {
            let (kop, body): (PostKop, String) = lees_frontmatter(p);
            let woorden = body.split_whitespace().count();
            Post { slug: slug_van(p), kop, html: markdown(&body), leestijd: (woorden / 200).max(1) }
        })
        .collect();
    posts.sort_by(|a, b| b.kop.datum.cmp(&a.kop.datum));

    // web/ → dist/, met versies voor cache-busting (dist/flex.wasm e.d. zet bouw.sh er vooraf in).
    let _ = fs::remove_dir_all(dist.join("css"));
    let _ = fs::remove_dir_all(dist.join("js"));
    kopieer_map(&wortel.join("web"), &dist);
    let mut versies = BTreeMap::new();
    for map in ["css", "js"] {
        for e in fs::read_dir(dist.join(map)).unwrap().flatten() {
            let rel = format!("{map}/{}", e.file_name().to_string_lossy());
            versies.insert(rel, hash(&fs::read(e.path()).unwrap()));
        }
    }
    let domeinen = site.domein.iter().map(|d| (d.id.clone(), d.clone())).collect();
    let c = Ctx { site: &site, versies, domeinen };

    let mut paden: Vec<String> = vec!["/".into(), "/cv/".into(), "/projecten/".into(), "/publicaties/".into(), "/blog/".into(), "/lab/".into(), "/lab/flex/".into(), "/lab/ik/".into(), "/lab/robotica/".into(), "/lab/taxonomie/".into(), "/lab/veld/".into()];
    schrijf(&dist, "/", &home(&c, &cv, &projecten, &posts));
    schrijf(&dist, "/cv/", &cv_pagina(&c, &cv, &projecten));
    schrijf(&dist, "/projecten/", &projecten_index(&c, &projecten));
    for p in &projecten {
        let pad = format!("/projecten/{}/", p.slug);
        schrijf(&dist, &pad, &project_pagina(&c, p));
        paden.push(pad);
    }
    schrijf(&dist, "/publicaties/", &publicaties(&c, &cv));
    schrijf(&dist, "/blog/", &blog_index(&c, &posts));
    for p in &posts {
        let pad = format!("/blog/{}/", p.slug);
        schrijf(&dist, &pad, &post_pagina(&c, p));
        paden.push(pad);
    }
    schrijf(&dist, "/blog/feed.xml", &feed(&c, &posts));
    schrijf(&dist, "/lab/", &lab_index(&c));
    schrijf(&dist, "/lab/flex/", &lab_flex(&c));
    schrijf(&dist, "/lab/ik/", &lab_ik(&c));
    schrijf(&dist, "/lab/robotica/", &lab_robotica(&c));
    schrijf(&dist, "/lab/taxonomie/", &lab_taxonomie(&c));
    schrijf(&dist, "/lab/veld/", &lab_veld(&c));
    schrijf(&dist, "/404.html", &niet_gevonden(&c));
    let mut sitemap = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for p in &paden {
        let _ = writeln!(sitemap, "<url><loc>{}{}</loc></url>", site.url, p);
    }
    sitemap.push_str("</urlset>\n");
    schrijf(&dist, "/sitemap.xml", &sitemap);
    schrijf(
        &dist,
        "/robots.txt",
        &format!("User-agent: *\nAllow: /\nDisallow: /inzicht/\nDisallow: /api/\nSitemap: {}/sitemap.xml\n", site.url),
    );

    // Build-info voor de System Inspector (na alle andere bestanden, zodat de groottes kloppen).
    let mut bestanden = Vec::new();
    alle_bestanden(&dist, &dist, &mut bestanden);
    bestanden.retain(|(p, _)| p != "build.json");
    bestanden.sort();
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| "onbekend".into());
    let mut b = format!(
        "{{\"gebouwd\":{},\"commit\":{},\"rustc\":{},\"generator\":\"bouw {} (Rust)\",\"paginas\":{},\"bestanden\":[",
        json(&env("BOUW_TIJD")),
        json(&env("BOUW_COMMIT")),
        json(&env("BOUW_RUSTC")),
        env!("CARGO_PKG_VERSION"),
        paden.len() + 1
    );
    b.push_str(&bestanden.iter().map(|(p, n)| format!("[{},{n}]", json(p))).collect::<Vec<_>>().join(","));
    b.push_str("]}\n");
    schrijf(&dist, "/build.json", &b);
    let totaal: u64 = bestanden.iter().map(|(_, n)| n).sum();
    println!("{} pagina's, {} bestanden, {} kB in {}", paden.len() + 1, bestanden.len(), totaal / 1024, dist.display());
}
