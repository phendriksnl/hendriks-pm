+++
titel = "meshtolk: één LoRa-stack voor meerdere meshes"
kort = "Gecombineerde Rust-stack (no_std, bouwt voor nRF52840) die Meshtastic, MeshCore en Reticulum vertaalt naar Cursor on Target (CoT) voor ATAK en SkirmTAK."
status = "Actief zijproject, fase 0 klaar"
afbeelding = "meshtolk.webp"
alt = "Ontwerpsite van meshtolk: de tolk tussen LoRa-meshes en TAK, met Meshtastic, MeshCore en Reticulum naast elkaar"
rol = "Ontwerp, architectuur en ontwikkeling"
stack = ["Rust (no_std)", "LoRa 868 MHz", "nRF52840 / SX1262", "Embassy", "CoT / TAK", "Meshtastic", "MeshCore", "Reticulum"]
domeinen = ["embedded", "architectuur", "software"]
scene = "waterval"
+++
Op een groot speelveld lopen al snel verschillende LoRa-radio's door elkaar die elkaar niet verstaan: **Meshtastic**,
**MeshCore** en **Reticulum/LXMF**. Ze delen dezelfde 868 MHz-band, maar gebruiken andere pakketten en kanalen.
**[meshtolk](https://meshtolk.barfu.nl)** ("tolk") is een Rust-zijproject dat die werelden samenbrengt en positie,
SOS en spelstatus als CoT aan ATAK en [SkirmTAK](/projecten/skirmtak/) aanbiedt.

- **Ontwerp & ideeënboom:** [meshtolk.barfu.nl](https://meshtolk.barfu.nl)

## Opbouw in lagen
- **Fase 0 — `meshtolk-kern` (klaar):** `no_std` Rust-kern (bouwt voor nRF52840) met gedeeld berichtmodel, compacte
  positie van 12 bytes, LoRa-zendtijdberekening, duty-cycle-budget met reserve voor SOS, ontdubbelen en brugregels.
- **Fase 1 — zelfstandige gateway:** MeshCore-companion over USB/TCP → CoT over TLS naast een veldserver.
- **Fase 2–3 — meerdere meshes & eigen firmware:** koppelingen met Meshtastic en Reticulum, gevolgd door eigen
  Embassy-firmware voor nRF52840 + SX1262 met fysieke knoppen voor geraakt, respawn en SOS (in een 3D-geprinte behuizing).
- **Fase 4 — integratie & webflasher:** de kern direct in de SkirmTAK-workspace, inclusief webflasher in de browser.

<figure class="foto breed">
<img src="/img/meshtolk-veldnode.webp" alt="Ontwerp van een veldnode-scherm met de tabel LORA MESH: nodes per team met SNR, hops en laatst gehoord" width="768" height="432" loading="lazy">
<figcaption>Ontwerp voor het veldnode-scherm: dezelfde speler via 5G én LoRa verschijnt één keer, met SNR, hops en wanneer hij het laatst gehoord is.</figcaption>
</figure>

## Ontwerpprincipes
- **Geen sleutels op de server:** bridging werkt alleen voor kanalen waarvan het team zelf de sleutel invoert.
- **Binnen de 868 MHz-limieten:** strikte bewaking van sub-band P (500 mW ERP, 10% duty cycle) met aparte SOS-reserve.
- **Eerlijke licentiescheiding:** MIT/Apache-2.0 voor de kern; een toekomstige Meshtastic-adapter blijft een losse GPL-3.0-crate.
