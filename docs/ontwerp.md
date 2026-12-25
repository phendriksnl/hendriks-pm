# Ontwerp hendriks.pm (portfolio, cv en blog van Patrick Hendriks)

**Stand: 2026-12-08.** Goedgekeurd door Patrick in de sessie van 2026-12-08 ("ja ga maar bouwen").

## Doel
Een portfoliosite die helpt bij het vinden van een nieuwe baan na de verhuizing naar Sneek. Twee soorten bezoekers:
recruiters/HR (willen snel ervaring en contact zien, vaak op een telefoon of via een LinkedIn-voorbeeld) en technisch
leidinggevenden (willen zien wat hij bouwt). Bron van alle inhoud: de tekst "Portfolio, CV & Website Context" van Patrick.

## Niet-doelen / anti-doelen
- Geen inhoud die alleen achter JavaScript of WASM zit (slecht vindbaar, slecht voor voorbeelden en schermlezers).
- Geen verborgen tekst voor zoekmachines (cloaking): wat Google leest is precies wat de bezoeker ziet.
- Geen tracking door derden, geen cookies, externe fonts of CDN's. Geen telefoonnummer en geen straatnaam (alleen
  "Sneek, Nederland"). Wel sinds 2026-12-20 eigen, eerste-partij bezoekersstatistiek voor de eigenaar (zie
  [INZICHT.md](INZICHT.md)): anonieme browser-ID in `localStorage`, geen volledige IP-adressen, DNT/GPC gerespecteerd
  en het dashboard staat achter een eigen loginpagina met sessiecookie (Basic Auth voor scripts kan ook).

## Gekozen aanpak (A + effectlaag)
Overwogen: (A) statische HTML uit een eigen Rust-generator met Rust/WASM-onderdelen, (B) volledige Leptos/Yew-app in
WASM, (C) Leptos met SSR-server. Gekozen: **A**, uitgebreid met een effectlaag zoals barfu.nl (party):
1. **Basis:** semantische HTML per pagina (cv, projecten, publicatie, blog, lab), schema.org JSON-LD (Person,
   ScholarlyArticle, BlogPosting), sitemap, Atom-feed, printstijl voor het cv. Werkt volledig zonder JavaScript.
2. **Effecten:** een WebGL2-achtergrond met scènes per sectie (raster, RF-waterval, netwerk, golven, sterren) die op
   scrollen en de muis reageren; rustig/stilstaand bij `prefers-reduced-motion` of zonder WebGL2.
3. **Showcase-modus (toets S):** de tekst schuift weg, de effecten schermvullend, scènes wisselen met ←/→.
   **System Inspector (toets I):** build-info, bundelgroottes, GPU, fps en het pad van bron tot browser.
   **Lab:** een vereenvoudigde FLEX-zender/ontvanger in Rust/WASM (2-FSK, BCH(31,21), interleaving, ruis).

## Techniek
- `bouw/`: Rust-programma; leest `inhoud/` (TOML + Markdown met TOML-frontmatter tussen `+++`), schrijft `dist/`.
  Formules (`$...$`) worden tijdens het bouwen MathML (geen KaTeX in de browser nodig).
- `flex/`: Rust → `wasm32-unknown-unknown` zonder wasm-bindgen (zelfde patroon als een ander eigen project).
- `web/`: CSS en kleine ES-modules (effecten, showcase, inspector, tijdlijnfilter, lab, statistiek).
- `inzicht/`: Rust-server (axum + rusqlite) voor de eerste-partij statistiek; SQLite in `/var/lib/hendriks-pm`,
  GeoIP lokaal uit DB-IP Lite. Zie [INZICHT.md](INZICHT.md).
- Taal: Nederlands; structuur laat een Engelse versie later toe.

## Hosting
Een NixOS-container (Proxmox-LXC, Caddy op :80) in het eigen homelab, neergezet met de dienst-route uit de homelab-repo.
De Caddy-edge in de cloud doet TLS voor `hendriks.pm`, `www.hendriks.pm` (→ redirect) en `patrick.barfu.nl`.
Bijwerken: `./rol-uit.sh` (bouwt en uploadt met een absoluut pad; dienst.sh werkt vanuit zijn eigen repo).

## Aan de bouwer overgelaten
Exacte kleuren, scènes, teksten van de knoppen; de eerste blogpost gaat over hoe deze site gebouwd is (feitelijk).
