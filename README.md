# hendriks.pm

Portfolio, cv en engineering notes van Patrick Hendriks. Bedoeld voor recruiters (snel ervaring en contact zien) en
technisch leidinggevenden (zien wat hij bouwt). Een eigen Rust-generator maakt er een statische site van. Live op
https://hendriks.pm (ook https://patrick.barfu.nl).
Ontwerp en keuzes: [docs/ontwerp.md](docs/ontwerp.md).

![Homepage van hendriks.pm met de WebGL2-rasterachtergrond](docs/img/home.jpg)

## Kenmerken
- **Gewone HTML als basis:** elke pagina (cv, projecten, publicaties, blog, lab) werkt volledig zonder JavaScript,
  met schema.org JSON-LD (Person, ScholarlyArticle, BlogPosting), sitemap, Atom-feed en een printstijl voor het cv.
- **Formules tijdens het bouwen:** `$…$` in Markdown wordt MathML, dus geen KaTeX in de browser.
- **Effectlaag:** een WebGL2-achtergrond met een scène per sectie (raster, waterval, netwerk, golven, sterren) die
  reageert op scrollen en de muis. Rustig of stilstaand bij `prefers-reduced-motion` of zonder WebGL2.
- **Showcase-modus (toets S):** de tekst schuift weg en de effecten worden schermvullend; ←/→ wisselt van scène,
  Esc gaat terug.
- **System Inspector (toets I):** build-info (commit, bouwtijd, rustc), bundelgroottes, wat zoekmachines lezen, GPU
  en fps.
- **Lab:** een vereenvoudigde FLEX-zender/ontvanger in Rust/WebAssembly (2-FSK, BCH(31,21), interleaving, ruis),
  plus interactieve pagina's over inverse kinematica en robotica (lidar, radar, point clouds, SLAM).
- **Inzicht (`/inzicht/`):** eerste-partij bezoekersstatistiek en een privé-dashboard met eigen loginpagina
  (sessiecookie): wie (anonieme bezoekers-ID), waar (stad/netwerk via lokale DB-IP-database), wanneer (heatmap) en
  wat (pagina's, bronnen, campagnes, scroll, doorkliks). Bezoekers krijgen geen cookies; geen volledige
  IP-adressen, geen externe partijen; DNT/GPC wordt gerespecteerd. Uitleg: [docs/INZICHT.md](docs/INZICHT.md).
- Geen tracking door derden, geen cookies, externe fonts of CDN's.

| Projectpagina | Blogpost |
|---|---|
| ![Projectpagina P2000](docs/img/project-p2000.jpg) | ![Blogpost "Over deze site"](docs/img/blog.jpg) |
| **Lab: FLEX-zender en -ontvanger** (`/lab/flex/`) | **System Inspector** (toets I) |
| ![FLEX-lab met waterval en zachte bits](docs/img/lab-flex.png) | ![System Inspector over de homepage](docs/img/inspector.png) |

![Showcase-modus: schermvullende rasterscène](docs/img/showcase.jpg)

## Architectuur
```mermaid
flowchart LR
    subgraph bron["Bron"]
        inhoud["inhoud/<br/>site.toml, cv.toml<br/>projecten/*.md, blog/*.md, lab/*.md"]
        web["web/<br/>CSS, JS-modules, afbeeldingen"]
        flexsrc["flex/<br/>Rust-crate"]
    end
    subgraph bouwsh["./bouw.sh"]
        test["cargo test -p flex"]
        wasm["cargo build --target wasm32<br/>(+ wasm-opt als aanwezig)"]
        gen["bouw/ (Rust-generator)<br/>Markdown + TOML → HTML, MathML"]
    end
    inzicht["inzicht/<br/>Rust-server: collector + dashboard<br/>SQLite + DB-IP Lite"]
    dist["dist/<br/>HTML, JSON-LD, sitemap,<br/>Atom-feed, build.json, flex.wasm,<br/>/inzicht/"]
    rol["./rol-uit.sh<br/>site + musl-binary via dienst-route"]
    live["hendriks.pm<br/>NixOS-container met Caddy<br/>achter Caddy-edge (TLS)"]
    browser["Browser<br/>HTML zonder JS +<br/>WebGL2-effecten, inspector, lab,<br/>anonieme statistiek"]

    flexsrc --> test --> wasm --> dist
    inhoud --> gen
    web --> gen
    gen --> dist
    inzicht --> rol
    dist --> rol --> live --> browser
```

## Opbouw
- `inhoud/`: alle tekst. `site.toml` (profiel, domeinen), `cv.toml` (werk, opleiding, techniek, publicatie),
  `projecten/*.md` en `blog/*.md` (Markdown met TOML-kop tussen `+++`; formules met `$…$` worden MathML),
  `lab/*.md` (uitleg bij de labpagina's).
- `bouw/`: Rust-generator die van `inhoud/` + `web/` een statische site in `dist/` maakt (HTML, JSON-LD, sitemap,
  Atom-feed, `build.json` voor de inspector).
- `flex/`: vereenvoudigde FLEX-zender/ontvanger in Rust → `flex.wasm` (lab, `/lab/flex/`), zonder wasm-bindgen.
- `inzicht/`: Rust-server voor eerste-partij statistiek: collector (`/api/analyse/*`), SQLite, GeoIP en het private
  dashboard (`/inzicht/`). zie [docs/INZICHT.md](docs/INZICHT.md).
- `web/`: CSS, JavaScript (effecten, showcase, inspector, cv-filter, lab, `analyse.js`) en afbeeldingen;
  `web/inzicht/` bevat de dashboardpagina.
- `docs/`: [ontwerp](docs/ontwerp.md), [inzicht](docs/INZICHT.md) en de afbeeldingen voor deze README (`docs/img/`).
- `bouw.sh`, `rol-uit.sh`: bouwen en uitrollen.

## Werken
Nodig: Rust met de targets `wasm32-unknown-unknown` en `x86_64-unknown-linux-musl`, plus `cargo-zigbuild` en `zig`
voor de inzicht-server; `wasm-opt` is optioneel.

```sh
./bouw.sh                                   # tests, wasm en site → dist/
(cd dist && python3 -m http.server 8000)    # lokaal bekijken (zonder collector)
./rol-uit.sh                                # site + inzicht-server bouwen en live zetten
```
`rol-uit.sh` uploadt `dist/` en de musl-binary van `inzicht` via de dienst-route uit de (aparte) homelab-repo en
gaat direct via SSH naar de container of, als die niet bereikbaar is, via de Proxmox-host. Doelen en paden komen
uit de omgeving of uit `${XDG_CONFIG_HOME:-$HOME/.config}/hendriks-pm/deploy.env` (buiten de repo; voorbeeld:
`deploy.env.example`). Hosting: zie [docs/ontwerp.md](docs/ontwerp.md#hosting). Dashboard:
https://hendriks.pm/inzicht/ (inloggegevens staan buiten deze repo).

Nieuwe blogpost: `inhoud/blog/JJJJ-MM-DD-slug.md` met een kop (`titel`, `datum`, `samenvatting`, `tags`, optioneel
`scene` = raster|waterval|netwerk|golven|sterren), dan `./rol-uit.sh`.

Toetsen op de site: **S** showcase-modus (←/→ scènes, Esc terug), **I** System Inspector.
