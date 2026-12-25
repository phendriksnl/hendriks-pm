+++
titel = "ledblok: 32×32 BLE-pixeldisplay als realtime rack- en P2000-scherm"
kort = "Eigen Rust-driver voor een 32×32 iPixel BLE-display op een M5Stack CoreMP135: live serverstatus, UPS-accu/vermogen, P2000-lichtkrant en Home Assistant-bediening."
status = "Actief, in productie"
afbeelding = "ledblok.webp"
alt = "Weergave van het 32×32 statusbeeld: klok, datum, zes serverblokjes (één rood) en het accupercentage en vermogen van de UPS"
url = "https://github.com/phendriksnl/ledblok"
rol = "Reverse-engineering BLE-protocol & bouw (Rust)"
stack = ["Rust", "Bluetooth LE (GATT)", "zbus / BlueZ", "MQTT Discovery", "M5Stack CoreMP135", "musl (armv7)"]
domeinen = ["embedded", "software", "infra"]
scene = "waterval"
+++
Een betaalbaar **32×32 BLE-pixeldisplay** (iPixel Color) omgebouwd tot een stil, direct afleesbaar statusscherm in het rack — aangestuurd vanaf een **M5Stack CoreMP135** in pure Rust.

## Wat het doet
- **Eigen BLE-protocolimplementatie:** praat rechtstreeks over GATT (`0xFA`) via BlueZ en pure-Rust D-Bus (`zbus`), zonder afhankelijkheid van telefoonapps of cloud.
- **Live statusscherm:** tijd, datum, zes serverblokjes (groen/rood/grijs via TCP-check elke 30 s) plus accupercentage en actueel vermogen van de UPS (oranje bij accubedrijf).
- **Lichtkrant bij gebeurtenissen:** directe melding bij een wegvallende server, stroomuitval/herstel of een P2000-melding in de eigen gemeente (in de kleur van de discipline).
- **Betrouwbaar & bestuurbaar:** herverbindt automatisch als het display buiten bereik of uit is, met Home Assistant **MQTT-discovery** (aan/uit, helderheid, modus, tekstveld) én een CLI (`info`, `klok`, `tekst`, `afbeelding`).

Gecompileerd als statische `musl`-binary voor `armv7` zodat het lichtgewicht meedraait op dezelfde edge-controller als de P2000- en UPS-bewaking.
