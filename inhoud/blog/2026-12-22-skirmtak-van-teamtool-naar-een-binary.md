+++
titel = "Van losse containers naar één Rust-binary: SkirmTAK"
datum = "2026-12-22"
samenvatting = "Hoe mijn airsoft-TAK-opzet met OpenTAKServer en RabbitMQ uitgroeide tot SkirmTAK: één statische Rust-binary met eigen webapp, Flows, API-explorer en een 320×240 touchscreen-menu op de CoreMP135."
afbeelding = "skirmtak-overzicht.webp"
alt = "Live Overzicht-dashboard van SkirmTAK met teambadges, noodmelding, mesh-teller, PMR446-kanaal en chat"
tags = ["Rust", "ATAK", "SkirmTAK", "Airsoft", "ARMv7", "Open Source"]
scene = "netwerk"
+++
Tot voor kort draaide ons airsoftteam [PewPatrol](https://pewpatrol.nl) op een klassieke stapel: OpenTAKServer,
RabbitMQ, een aparte webserver en een losse Rust-dashboardserver. Dat werkte, maar zodra je het wilt meenemen naar
een veld — of aan een ander team wilt uitleggen — wil je niet een halve datacentrumstack hoeven onderhouden.

De oplossing werd **[SkirmTAK](https://skirmtak.com)** ([GitHub](https://github.com/phendriksnl/skirmtak)): één
statisch gelinkte Linux-binary in Rust met SQLite, een eigen certificaatautoriteit, een Mumble-spraakserver, een
MQTT-broker (inclusief TLS op poort 8883), een Meshtastic-gateway, een PMR446-ontvanger, de webapp in WebAssembly én
sinds v0.1.2 zelfs **Flows** (EdgeLink, Node-RED herschreven in Rust).

## Wat het in de praktijk oplevert
- **Eén bestand vervangen = updaten.** Geen Docker, geen Python-virtualenvs, geen broker die omvalt.
- **Klaar voor het veld.** Een team zonder IT-afdeling draait het op een goedkope VPS, een Raspberry Pi of — zoals ik
  nu test — een **M5Stack CoreMP135**. De compacte `armv7`-build zonder Flows is 23 MB en gebruikt op het apparaat
  **11,7 MB RAM**. Het bijbehorende 320×240 touchscreen-menu (`crates/skirmtak-lcd`) weegt 426 KB en draait in
  **0,74 MB RAM**.
- **Patronen hergebruikt uit mijn eigen apps.** De nieuwe interface (donker leisteen met amber `#f2a541`, inklapbare
  zijbalk, Overzicht-dashboard en de interactieve API-explorer met live `▶`-knop) leent rechtstreeks ideeën van
  [P2000](https://p2000.barfu.nl), [kaartpraat](https://kaartpraat.barfu.nl) en vertoon.

<figure class="foto">
<img src="/img/skirmtak-kaart.webp" alt="Live luchtfoto van een airsoftveld in SkirmTAK met spawns, spelers, labels met donkere achtergrond en zoomknoppen" width="1400" height="860" loading="lazy">
<figcaption>Live kaartbeeld in SkirmTAK v0.1.3 met luchtfoto, spawns, donkere label-achtergronden en een actieve melding.</figcaption>
</figure>

## Wat ik meeneem naar de volgende sprints
Alle grotere ideeën staan inmiddels open op [roadmap.skirmtak.com](https://roadmap.skirmtak.com) en
[roadmap.pewpatrol.nl](https://roadmap.pewpatrol.nl): een **evenementmodus** waarbij een veld één server draait en
teams met hun eigen server aanhaken (met kanten voor rood en blauw en een scorebord), **telefonie** via SIP naast
Mumble (gekoppeld aan `rustpbx`), een **3D-veld** via Gaussian splatting na een dronevlucht, en een concept voor een
getrapte federatie met een bond als **NABV**.

Eerst maar eens een gewone speeldag testen — en doorbouwen aan chat in tabbladen, het wallboard en offline
luchtfoto-tegels in de browser.
