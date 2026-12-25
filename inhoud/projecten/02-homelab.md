+++
titel = "Gedistribueerde edge- & 10-inch DIN-rail-homelab"
kort = "Een eigen multi-site infrastructuur met industriële controllers, 5G-failover, noodstroom en declaratief beheer."
status = "Actief, doorlopende R&D"
afbeelding = "homelab-rack.webp"
alt = "Het 10-inch rack: bovenop de 5G-router en een LilyGO T-Echo, binnenin een M5Stack CoreMP135 met het P2000-scherm naast een StamPLC op DIN-rail"
stack = ["NixOS", "Proxmox", "ZeroTier", "M5Stack CoreMP135", "StamPLC", "Linux", "5G-failover", "APC Back-UPS", "Zenoh", "Home Assistant"]
domeinen = ["infra", "embedded", "architectuur"]
scene = "raster"
+++
Opzet en beheer van een eigen infrastructuur over meerdere locaties, met als hart een compacte 10-inch
DIN-rail-rackomgeving.

## Onderdelen
- **Industriële controllers:** M5Stack CoreMP135 (Linux op een Cortex-A7) en een StamPLC voor schakel- en
  meettaken.
- **Connectiviteit:** 5G als failover naast vast internet, en een overlaynetwerk tussen de locaties.
- **Noodstroom:** een APC Back-UPS waarvan de status (via NUT) op de berichtenbus staat, zodat de rest van het
  systeem kan reageren op stroomuitval.
- **Reproduceerbaar beheer:** diensten draaien als containers op een Proxmox-cluster en worden declaratief
  beschreven (Nix-flake). Een nieuwe dienst neerzetten is één regel configuratie en één commando; back-ups
  gaan kruiselings tussen de locaties.
- **Domotica en radio:** Home Assistant met Zigbee en Thread/Matter, een WebSDR en een [Meshtastic-zonnenode](/projecten/meshtastic/), allemaal
  aangesloten op dezelfde Zenoh/MQTT-bus.

Hoe de locaties samen één netwerk vormen (ZeroTier, DNS, single sign-on, back-ups) staat in
[Mijn netwerk: drie locaties, één overlay](/blog/netwerk-drie-locaties/).

Deze website draait er zelf ook op: zie de System Inspector (toets **I**) voor het pad van bron tot browser.
