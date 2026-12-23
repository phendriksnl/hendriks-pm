+++
titel = "SkirmTAK: een complete TAK-server in één Rust-binary"
kort = "Opvolger van mijn OpenTAKServer-opzet: een open-source TAK-server in één statisch gelinkte Rust-binary met eigen webapp, Flows, spraak, radio, LoRa en een 320×240 touchscreen-menu op de CoreMP135."
status = "Actief, open source (MIT / Apache-2.0)"
afbeelding = "skirmtak-overzicht.webp"
alt = "Live Overzicht-dashboard van SkirmTAK v0.1.3 met 8 online spelers (Blauw 5, Rood 6), actieve 911-melding, 3 LoRa-nodes, PMR446 CH7 en chatkaartjes in teamkleur"
rol = "Initiatief, architectuur, ontwerp en ontwikkeling"
stack = ["Rust", "egui/WASM", "Axum", "SQLite", "EdgeLink (Flows)", "Mumble", "MQTT (TLS)", "Meshtastic", "RTL-SDR / PMR446", "ARMv7 / CoreMP135"]
domeinen = ["software", "infra", "hardware"]
scene = "netwerk"
+++
Eerder draaide ik voor mijn airsoftteam [PewPatrol](https://pewpatrol.nl) een losse OpenTAKServer met RabbitMQ en een
eigen dashboard. Dat werkte, maar het waren veel bewegende delen voor een team dat gewoon in het bos wil spelen.
De opvolger is **[SkirmTAK](https://skirmtak.com)**: dezelfde TAK-wereld voor ATAK, iTAK en WinTAK, maar dan als
**één statisch gelinkte Rust-binary** zonder Docker, Python of losse broker.

- **Website & download:** [skirmtak.com](https://skirmtak.com) · [roadmap.skirmtak.com](https://roadmap.skirmtak.com)
- **Broncode (MIT / Apache-2.0):** [github.com/phendriksnl/skirmtak](https://github.com/phendriksnl/skirmtak)
- **Live bij ons team:** [pewpatrol.nl](https://pewpatrol.nl) · [roadmap.pewpatrol.nl](https://roadmap.pewpatrol.nl) · [demo (`demo / demo`)](https://pewpatrol-demo.barfu.nl)

<figure class="foto">
<img src="/img/skirmtak-overzicht.webp" alt="Live Overzicht-dashboard van SkirmTAK met teambadges, noodmelding, mesh-teller, PMR446-kanaal en chat in teamkleur" width="1400" height="860" loading="lazy">
<figcaption>Het live Overzicht-dashboard van SkirmTAK (v0.1.3) met gesimuleerde spelers, LoRa-mesh en een 911-melding.</figcaption>
</figure>

## Wat er allemaal in zit
- **TAK-kern en teamscheiding:** CoT over TCP en TLS met clientcertificaten, eigen CA, QR-koppeling voor ATAK en iTAK,
  device profiles, blauw en rood gescheiden en een vertraagd openbaar beeld tegen spieken.
- **Webapp in Rust/WASM:** donker en licht thema, inklapbare zijbalk, Overzicht-dashboard, live kaart met clustering
  en **MIL-STD-2525-symbolen** (infanterie, verkenning, pantser, mortier, medic, HQ, drone), terugkijken met tijdlijn,
  Commandopost met berichtkaartjes in teamkleur, filters en omroep.
- **Ingebouwde Flows (EdgeLink):** een Node-RED-compatibele flow-engine in Rust, direct in de binary en de webapp
  (`/flows/`, alleen voor beheerders). Gebruikt voor koppelingen als "medic → sirene" of automatische omroepen.
- **Spraak, radio en LoRa:** ingebouwde Mumble-server (zelfde accounts), Meshtastic-gateway (USB/TCP/MQTT) en
  PMR446-ontvanger op alle 16 kanalen via RTL-SDR.
- **Interactieve API-explorer:** geïnspireerd op mijn eigen [P2000-webapp](https://p2000.barfu.nl) — REST met een
  live `▶`-knop, WebSocket, Server-Sent Events (SSE), MQTT (TLS op poort 8883), HMAC-webhooks en FreeTAKServer-compatibele
  routes.

<figure class="foto">
<img src="/img/skirmtak-api.webp" alt="Interactieve API-explorer in SkirmTAK met gekleurde badges voor GET, POST, WS, SSE en MQTT en live testknoppen" width="1400" height="860" loading="lazy">
<figcaption>De ingebouwde API-explorer: zelfde idee als op p2000.barfu.nl, met live GET-probes en kopieerbare voorbeelden.</figcaption>
</figure>

## Ook op draagbare hardware: M5Stack CoreMP135
Voor demo's en velddagen bouwde ik SkirmTAK ook zonder Flows voor 32-bit ARM (`armv7-unknown-linux-musleabihf`,
**23 MB** statisch) en zette dat op mijn **M5Stack CoreMP135**. Daarbij draait een eigen **320×240 touchscreen-menu**
(`crates/skirmtak-lcd`, **426 KB** statisch, `embedded-graphics` + `qrcode`) op `/dev/fb1` met vier grote tabs:
**STATUS**, **QR**, **POORT** en **INFO**.

<figure class="foto">
<img src="/img/skirmtak-lcd.webp" alt="320x240 LCD-schermpje van een M5Stack CoreMP135 met het SkirmTAK-touchscreenmenu: STATUS, QR, POORT en INFO" width="640" height="480" loading="lazy">
<figcaption>Rechtstreeks uit /dev/fb1 van de CoreMP135: 11,7 MB RAM voor de server en 0,74 MB RAM voor het schermpje.</figcaption>
</figure>

## Ideeën op de roadmap
Op [roadmap.skirmtak.com](https://roadmap.skirmtak.com) en de interactieve [ideeënboom](https://roadmap.skirmtak.com/tree/) staan
de grotere plannen uitgewerkt (125 knopen in 12 takken, met keuzepunten en afhankelijkheden):
- **Evenementmodus:** het veld draait één server, teams haken met hun eigen teamserver aan, met regels per koppeling,
  **kanten (rood/blauw)**, marshal-rol en scorebord.
- **NABV als rootserver:** getrapte federatie met OIDC-lidmaatschap en inschrijf-API, zonder live GPS-tracks naar de bond.
- **MeshCore Open TAK & meshtolk:** uitbreiding naar meerdere LoRa-meshes via zijproject [meshtolk](https://meshtolk.barfu.nl).
- **Telefonie (SIP naast Mumble):** koppelen met `rustpbx` — SOS-belronde naar marshals, DECT-handsets, luidsprekers
  en oude veldtelefoons als doel.
- **3D-veld (Gaussian splatting):** een drone-video omzetten in een vliegbaar 3D-model voor briefings (kandidaat: Brush).
- **3D-geprinte behuizingen & bevestigingen (onderzoek):** vestbevestigingen, tasframes voor losse apparaten en eigen behuizingen.
- **ZeroTier & Zenoh:** optionele netwerk- en sensorbus naast de bestaande koppelingen.

## Verwant in mijn homelab
- [P2000-webapp & decoder](https://p2000.barfu.nl) — de oorsprong van de UI-patronen, de API-explorer en de `fb.rs`-framebufferbackend.
- [Kaartpraat](https://kaartpraat.barfu.nl) — inspiratie voor offline vectorkaarten, clustering en chat-docking.
- [vertoon](https://github.com/phendriksnl/vertoon) — narrowcasting-editor; kandidaat voor het wallboard op de commandopost.
