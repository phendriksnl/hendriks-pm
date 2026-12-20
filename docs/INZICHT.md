# Inzicht: bezoekersstatistiek op hendriks.pm

**Sinds: 2026-12-20.** Eigen, eerste-partij statistiek achter https://hendriks.pm/inzicht/ (ook
https://patrick.barfu.nl/inzicht/). Geen Google Analytics of andere externe partij.

## Wat laat het dashboard zien?
- **Kerncijfers:** bezoekers (nieuw/terugkerend), sessies, paginaweergaven, gemiddelde sessieduur, bounce en
  doorkliks, met vergelijking met de vorige periode. Periodes: 24 uur, 7/30/90 dagen, 1 jaar of alles.
- **Wie:** lijst van anonieme bezoekers met stad/land, netwerk/organisatie (ASN), apparaat/browser/OS, bron,
  laatste bezoek, sessies, paginaweergaven en kliks. Zoeken en klikken op een bezoeker geeft de tijdlijn per sessie
  (pagina's, verblijftijd, scrolldiepte, doorkliks).
- **Waar:** landen, steden en netwerken/organisaties.
- **Wanneer:** heatmap van sessies per weekdag en uur (Europe/Amsterdam), plus recente activiteit.
- **Wat:** populaire pagina's (weergaven, bezoekers, gemiddelde tijd, scroll), instap- en uitstappagina's, bronnen,
  verwijzende sites, UTM-campagnes, apparaten, browsers, besturingssystemen, talen en doorkliks.
- **Export:** CSV met de bezoekerslijst van de gekozen periode.

## Privacy en beperkingen
- **“Wie” is geen naam.** Zonder login of formulier kan een bezoeker niet bij naam worden geïdentificeerd. Een
  bezoeker is een willekeurige ID (UUID) die `web/js/analyse.js` in `localStorage` onder `hp_bezoeker` bewaart.
- **Geen bezoekerscookies, geen volledige IP-adressen.** De collector gebruikt het IP alleen tijdelijk voor de
  lokale DB-IP Lite-lookup (stad, land, netwerk) en slaat het IP zelf niet op. De bezoeker krijgt geen cookie.
  Alleen het privé-dashboard gebruikt na inloggen één noodzakelijke HttpOnly-sessiecookie (`hp_inzicht`, 30 dagen).
- **DNT/GPC:** als `navigator.doNotTrack === "1"` of `navigator.globalPrivacyControl === true` is, laadt
  `analyse.js` niets en wordt er niets verstuurd.
- **Bots:** verzoeken met een bekende crawler/bot-useragent of zonder useragent worden niet opgeslagen.
- **Bewaartermijn:** paginaweergaven en kliks ouder dan 730 dagen worden bij het starten van de server verwijderd;
  lege sessies/bezoekers gaan mee.
- **Sessies:** een nieuwe sessie begint na 30 minuten zonder activiteit. De duur loopt van eerste tot laatste
  activiteit; verblijftijd wordt alleen geteld zolang het tabblad zichtbaar is (max. 30 min per pagina).
- **Herkomst:** first touch per sessie op basis van UTM-parameters of `document.referrer`. LinkedIn en sommige
  mailclients sturen soms geen verwijzer mee; dan wordt het “Direct”. Zoekmachines en AI-crawlers die zich als
  gewone browser voordoen kunnen in de lijst komen; de IP-locatie en het netwerk maken dat meestal zichtbaar.
- **Locatie is een schatting** op stadniveau en kan afwijken bij VPN, proxy of mobiel netwerk.

## Techniek
```
browser --(analyse.js POST)--> Caddy op CT 137 --(/api/analyse/*, /inzicht*)--> inzicht-server :8091
                                   |                                                  |
                                   +--(overige paden)--> /var/www/patrick            +--> SQLite /var/lib/hendriks-pm/inzicht.sqlite
                                                                                       +--> DB-IP Lite (city + ASN, lokaal)
```
- `web/js/analyse.js` wordt op elke gewone pagina geladen (niet op `/inzicht/`) en stuurt:
  - `POST /api/analyse/bezoek` bij het laden: bezoeker-ID, pad, titel, verwijzer, taal, scherm, UTM-velden;
  - `POST /api/analyse/verblijf` bij tabblad verbergen/sluiten: verblijftijd en maximale scrolldiepte;
  - `POST /api/analyse/klik` bij externe links, `mailto:` en downloads (pdf/docx/odt/rtf/zip).
- `inzicht/` is een aparte Rust-crate in de workspace (axum + rusqlite + maxminddb). De binary wordt met
  `cargo zigbuild --release -p inzicht --target x86_64-unknown-linux-musl` gebouwd (statisch, ±4 MB).
- `GET /inzicht/` toont zonder geldige sessie een eigen loginpagina (HTTP 200, geen native browserpopup).
  `POST /api/analyse/inloggen` controleert gebruiker en wachtwoord en zet een `HttpOnly; SameSite=Lax; Secure`
  sessiecookie (`hp_inzicht`, 30 dagen); de sessietokens staan in de tabel `beheer_sessies` in SQLite.
  `POST /api/analyse/uitloggen` (knop “Uitloggen” in het dashboard) verwijdert de sessie en het cookie.
  De data-API (`GET /api/analyse/dashboard`, `/bezoeker`, `/export.csv`) accepteert die sessiecookie en/of
  HTTP Basic Auth (handig voor `curl`/scripts). De gebruikersnaam en het wachtwoord komen uit
  `/var/lib/secrets/hendriks-pm.env` op CT 137 (root, 0600). Zonder wachtwoord blijft het dashboard dicht.
- De collector is openbaar maar begrensd: body max. 16 kB, origin/referer-controle, eenvoudige rate-limit
  (240 verzoeken/min per IP; inloggen 15 pogingen/min per IP) en padvalidatie.
- Caddy op de hetzner-edge zet `X-Bezoeker-IP` uit het echte remote-adres (in `deploy/caddy/sites/60-patrick.caddy`
  in de homelab-repo); de Caddy in CT 137 geeft die header door aan de inzicht-server. Zo weet de collector het
  echte bezoekersadres ondanks de proxy-keten.
- NixOS-configuratie: `nix/services/patrick.nix` in de homelab-repo (CT 137, service `patrick`), inclusief
  DB-IP-pakketten en systemd-unit `hendriks-inzicht`.
- Uitrollen: `./rol-uit.sh` in deze repo (bouwt site + binary, uploadt beide en herstart de dienst).

## Inloggegevens en beheer
- Dashboard: https://hendriks.pm/inzicht/ — log in op de pagina zelf (gebruiker `patrick` + wachtwoord).
  Inloggen met `curl -u` (Basic Auth) blijft ook werken voor scripts.
- Gebruiker en wachtwoord staan op de werkplek in `~/.config/homelab/geheimen.env` onder
  `HENDRIKS_INZICHT_GEBRUIKER` en `HENDRIKS_INZICHT_WACHTWOORD` (en zijn met dezelfde waarden gezet in
  `/var/lib/secrets/hendriks-pm.env` op CT 137). Wachtwoord wijzigen: pas beide bestanden aan en herstart
  `hendriks-inzicht` op CT 137. Bestaande sessies blijven tot 30 dagen geldig; verwijder desnoods
  `beheer_sessies` uit de SQLite-database om iedereen uit te loggen.
- Database: `/var/lib/hendriks-pm/inzicht.sqlite` op CT 137 (blijft bij de container; back-up loopt mee met de
  Proxmox-back-up). Handmatig leegmaken: stop de dienst, verwijder het `.sqlite`-bestand en start opnieuw.

## Lokaal draaien (ontwikkeling)
```sh
cargo test -p inzicht
cargo zigbuild --release -p inzicht --target x86_64-unknown-linux-musl
INZICHT_LISTEN=127.0.0.1:8091 INZICHT_DB=/tmp/inzicht.sqlite INZICHT_WEB=$PWD/dist/inzicht \
INZICHT_WACHTWOORD=test INZICHT_GEBRUIKER=patrick INZICHT_COOKIE_SECURE=false \
INZICHT_DBIP_CITY=/nix/store/...-dbip-city-lite-2026-05 \
INZICHT_DBIP_ASN=/nix/store/...-dbip-asn-lite-2026-05 \
RUST_LOG=info cargo run -p inzicht
```
De collector-endpoints zijn lokaal te testen met `curl` (zie de tests in `inzicht/src/`). Het dashboard zelf is
bereikbaar op http://127.0.0.1:8091/inzicht/ (loginpagina; `INZICHT_COOKIE_SECURE=false` voor lokale HTTP).
De productiesite serveert `/inzicht/` via Caddy; de statische bestanden staan in `dist/inzicht/` na `./bouw.sh`.
