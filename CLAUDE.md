# CLAUDE.md / AGENTS.md: hendriks-pm

Instructies voor AI-agents en mensen die hier werken. `AGENTS.md` is een symlink naar dit bestand.

## In één alinea

Bron van de persoonlijke portfolio-, cv- en blogsite hendriks.pm. Een eigen Rust-generator (`bouw/`) maakt van
`inhoud/` (TOML + Markdown) en `web/` (CSS, JS, afbeeldingen) een statische site in `dist/`: gewone HTML die zonder
JavaScript werkt, met JSON-LD, sitemap, Atom-feed en formules als MathML. Daarbovenop een WebGL2-effectlaag, een
showcase-modus (S), een System Inspector (I) en labpagina's, waaronder een FLEX-zender/ontvanger in Rust → WASM
(`flex/`). `inzicht/` is een kleine Rust-server voor eerste-partij bezoekersstatistiek met een privé-dashboard.
Ontwerp: `docs/ontwerp.md`; statistiek: `docs/INZICHT.md`.

## Taal en stijl

- Inhoud, docs, commentaar en commitberichten in het **Nederlands**; identifiers grotendeels ook. Volg het bestand.
- Rust edition 2024 voor alle drie de crates (`bouw`, `flex`, `inzicht`); release-profiel klein (`opt-level = "s"`,
  LTO, `panic = "abort"`).
- Frontend: losse ES-modules in `web/js/`, één stylesheet `web/css/site.css`; geen bundler, geen framework.

## Harde regels

1. **Deze repo is publiek.** Geen interne IP-adressen, hostnamen van privé-infrastructuur, containernummers,
   e-mailadressen, thuispaden of verwijzingen naar geheimenbestanden toevoegen in code, inhoud, docs of
   commitberichten. Wat al op de site staat (naam, publieke profielen) is bewust; voeg geen nieuwe persoonsgegevens
   van anderen toe.
2. **Geen geheimen in git**: inloggegevens van het inzicht-dashboard en andere wachtwoorden komen uit de omgeving
   (`INZICHT_*`), nooit uit de repo of tests.
3. **Elke pagina werkt zonder JavaScript.** JS en WebGL2 zijn een laag erbovenop; respecteer
   `prefers-reduced-motion` en een ontbrekende WebGL2.
4. **Geen derden**: geen trackers, cookies voor bezoekers, externe fonts, CDN's of externe scripts. Inzicht slaat
   geen volledige IP-adressen op en respecteert DNT/GPC (zie `docs/INZICHT.md`).
5. `web/js/taxonomie-data.js` wordt gegenereerd door `scripts/taxonomie-data.py` (met lekfilter) en ingecheckt;
   niet met de hand bewerken.
6. Niet uitrollen (`./rol-uit.sh`) zonder expliciete opdracht. `dist/` en `target/` staan in `.gitignore`.

## Kaart

| Pad | Wat |
|---|---|
| `inhoud/site.toml`, `inhoud/cv.toml` | profiel en domeinen; cv (werk, opleiding, techniek, publicaties) |
| `inhoud/projecten/*.md` | projectpagina's: TOML-kop tussen `+++` (`titel`, `kort`, `status`, `url`, `afbeelding`, `stack`, `domeinen`, `scene`) + Markdown |
| `inhoud/blog/JJJJ-MM-DD-slug.md` | blogposts (`titel`, `datum`, `samenvatting`, `tags`, optioneel `scene`, `afbeelding`) |
| `inhoud/lab/*.md` | uitleg bij de labpagina's (ik, robotica, taxonomie, veld) |
| `bouw/src/main.rs` | de generator: Markdown + TOML → HTML, MathML, JSON-LD, sitemap, feed, `build.json` (`BOUW_*`-omgeving) |
| `flex/src/lib.rs` | vereenvoudigde FLEX (2-FSK, BCH(31,21), interleaving, ruis) → `flex.wasm`, zonder wasm-bindgen |
| `inzicht/src/` | statistiekserver: `main.rs` (routes, collector `/api/analyse/*`, login), `db.rs` + `schema.sql` (SQLite), `geo.rs` (DB-IP Lite), `ua.rs`, `util.rs` |
| `web/js/` | `app.js`, `effecten.js` (WebGL2-scènes), `inspector.js`, `cv.js`, `analyse.js`, `lab-*.js` |
| `web/inzicht/` | dashboard- en loginpagina |
| `web/img/` | afbeeldingen voor projecten en blog |
| `scripts/taxonomie-data.py` | genereert de publieke taxonomie-deelboom voor `/lab/taxonomie/` |
| `docs/` | `ontwerp.md`, `INZICHT.md`, `img/` (README-beelden) |
| `bouw.sh`, `rol-uit.sh` | bouwen naar `dist/`; bouwen + uitrollen |

## Bouwen, testen, uitrollen

Nodig: Rust met targets `wasm32-unknown-unknown` en `x86_64-unknown-linux-musl`, `cargo-zigbuild` + `zig` voor
`inzicht`; `wasm-opt` optioneel.

```sh
./bouw.sh                                   # cargo test -p flex, flex.wasm, generator -> dist/
(cd dist && python3 -m http.server 8000)    # lokaal bekijken (zonder collector)
cargo test -p inzicht                       # statistiekserver
```

Lokaal draaien van `inzicht` met testwaarden: zie "Lokaal draaien" in `docs/INZICHT.md`. Uitrollen (alleen op
verzoek): `./rol-uit.sh` bouwt site en musl-binary en zet ze live.

## Controleren voor je klaar bent

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
./bouw.sh
```

- Bekijk gewijzigde pagina's lokaal, ook met JavaScript uit.
- `git diff` nalopen op interne adressen, namen en geheimen (regel 1 en 2).
- Geen zware builds naast elkaar draaien.
