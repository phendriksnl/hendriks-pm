# hendriks.pm

Portfolio, cv en engineering notes van Patrick Hendriks. Live op https://hendriks.pm (ook https://patrick.barfu.nl).
Ontwerp en keuzes: [docs/ontwerp.md](docs/ontwerp.md).

## Opbouw
- `inhoud/`: alle tekst. `site.toml` (profiel, domeinen), `cv.toml` (werk, opleiding, techniek, publicatie),
  `projecten/*.md` en `blog/*.md` (Markdown met TOML-kop tussen `+++`; formules met `$…$` worden MathML).
- `bouw/`: Rust-generator die van `inhoud/` + `web/` een statische site in `dist/` maakt (HTML, JSON-LD, sitemap,
  Atom-feed, `build.json` voor de inspector).
- `flex/`: vereenvoudigde FLEX-zender/ontvanger in Rust → `flex.wasm` (lab, `/lab/flex/`).
- `web/`: CSS, JavaScript (effecten, showcase, inspector, cv-filter, lab) en afbeeldingen.

## Werken
```sh
./bouw.sh                                   # tests, wasm en site → dist/
(cd dist && python3 -m http.server 8000)    # lokaal bekijken
~/p2000coremp135/scripts/dienst.sh upload patrick dist   # live zetten
```
Nieuwe blogpost: `inhoud/blog/JJJJ-MM-DD-slug.md` met een kop (`titel`, `datum`, `samenvatting`, `tags`, optioneel
`scene` = raster|waterval|netwerk|golven|sterren), dan `./bouw.sh` en uploaden.

Toetsen op de site: **S** showcase-modus (←/→ scènes, Esc terug), **I** System Inspector.
