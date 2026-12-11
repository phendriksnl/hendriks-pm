+++
titel = "Meshtastic-zonnenode in Sneek: bijdragen aan het LoRa-netwerk"
kort = "Een Meshtastic-node op zonne-energie in de binnenstad van Sneek die berichten van anderen doorgeeft, met een eigen Rust-brug naar de Nederlandse meshkaart en Home Assistant."
status = "Actief, draait sinds november 2026"
url = "https://meshmap.net"
afbeelding = "meshtastic-kaart.webp"
alt = "De Meshtastic-zonnenode met antenne en zonnepaneel aan een beugel onder de dakrand"
rol = "Opzet, configuratie en eigen brugsoftware"
stack = ["Meshtastic", "LoRa 868 MHz", "Seeed SenseCAP Solar Node P1 Pro", "Rust", "Bluetooth LE", "MQTT", "Home Assistant"]
domeinen = ["embedded", "infra"]
scene = "golven"
+++
Meshtastic is een open mesh-netwerk over LoRa: kleine radio's op 868 MHz die tekstberichten, posities en
telemetrie van node naar node doorgeven, zonder telefoonnetwerk of internet. Hoe meer nodes er zijn, hoe verder
een bericht komt. Daarom hangt er bij mij in de binnenstad van Sneek een node buiten: de
**"Sneek Binnenstad Solar ↑↓" (SNKS)**. Hij is bedoeld om bij te dragen aan het netwerk in de regio, niet alleen
om zelf berichten te sturen.

<figure class="foto">
<img src="/img/meshtastic.webp" alt="De zonnenode hangt aan een beugel onder de dakrand, met uitzicht over de daken van de binnenstad van Sneek" width="900" height="1195" loading="lazy">
<figcaption>De node onder de dakrand, boven de daken van de binnenstad.</figcaption>
</figure>

## De node
- **Hardware:** een Seeed SenseCAP Solar Node P1 Pro: LoRa-radio, accu en zonnepaneel in één behuizing. Hij
  draait volledig op zonne-energie.
- **Instellingen:** de Nederlandse standaard (EU_868, preset LongFast) en de rol `CLIENT`. Een CLIENT herhaalt
  berichten van anderen gewoon. De rollen ROUTER en REPEATER zijn bedoeld voor hoge, vrije plekken zoals torens
  en daken; in een stad met weinig hoogte kosten ze vooral extra stroom en zendtijd, en dat is eerder schadelijk
  voor de mesh dan nuttig.
- **Op de kaart:** de node staat op [meshmap.net](https://meshmap.net) en op de kaart van de Nederlandse
  community, [map.potatonet.nl](https://map.potatonet.nl). Op meshmap.net staat de positie afgerond op een paar honderd meter.
- **Regio-afspraak:** berichten gaan onder het topic voor postcodegebied 86xx naar de MQTT-server van
  [nedermesh.nl](https://nedermesh.nl). In dat gebied zat nog niemand; Sneek is nu het eerste stukje.

## meshbrug: eigen software tussen radio en internet
De node praat via Bluetooth LE met de CoreMP135 in mijn meterkast. Daarop draait **meshbrug**, een kleine dienst
die ik in Rust schreef (BlueZ over D-Bus, cross-gecompileerd voor ARMv7, maximaal 32 MB geheugen).
- **Naar de community:** de mesh-pakketten gaan via Meshtastics *MQTT client proxy* naar nedermesh, met
  up- én downlink (de ↑↓ in de naam). Berichten uit andere delen van het land komen zo ook in de lokale mesh, en
  andersom.
- **Naar Home Assistant:** accuspanning, zonnestroom, kanaalbelasting, zendtijd en het aantal nodes in de mesh
  worden sensoren. Binnenkomende tekstberichten worden gebeurtenissen waar automatiseringen op kunnen reageren.
- **Robuust:** de brug verbindt zelf opnieuw na een storing of een herstart van de node, en stuurt elke vijf minuten
  een hartslag.

## Wat ik ervan leerde
- **Bluetooth-bereik is de zwakke schakel, niet LoRa.** Met de eerste USB-dongle was het signaal naar de node
  (−96 dBm) te zwak voor een stabiele verbinding. Met een Parani UD100 met externe antenne werd dat −80 dBm, en
  sindsdien is het stabiel.
- **Kaarten hebben hun eigen regels.** De officiële server accepteert alleen afgeronde posities (tussen ongeveer
  364 m en 23 km), en de firmware neemt niet elke ingestelde precisie over. Het duurde even voordat helder was
  welke positie waar terechtkomt.
- **Eén verbinding tegelijk.** De node accepteert maar één Bluetooth-verbinding. Instellingen wijzigen kan dus
  alleen als de brug even stilstaat, en dat staat zo in de documentatie.
