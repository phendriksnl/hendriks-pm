+++
titel = "SCADA, HMI & Eclipse Zenoh-demo voor de voedselproductie (Wiegers Process Innovations)"
kort = "Interactieve presentatie- en demopagina voor mijn sollicitatiegesprek bij Wiegers Process Innovations in Gorredijk: ISA-101 HMI, Eclipse Zenoh-bus, HACCP/CIP-logging en ZeroTier."
status = "Actief · live demo (december 2026)"
url = "https://wiegers.barfu.nl/"
rol = "Architectuur, ontwerp en bouw (sollicitatiedemo)"
stack = ["ISA-101 HMI", "Eclipse Zenoh", "ZeroTier", "PLC / OPC-UA", "HACCP / CIP", "NixOS", "Rust"]
domeinen = ["architectuur", "embedded", "infra"]
scene = "netwerk"
+++
Voor mijn sollicitatiegesprek op maandag als **Software Engineer / Inbedrijfsteller** bij **Wiegers Process Innovations** in Gorredijk heb ik een interactieve presentatie- en demopagina gebouwd. De kern: laat hard real-time besturing en safety gewoon op de PLC staan, maar plaats erboven één lichte, open databus op basis van **Eclipse Zenoh**.

## Wat er in de demo zit
- **Live ISA-101 SCADA/HMI-simulator:** een virtuele voedselproductielijn (menger, kook- & pectine-unit met CCP-bewaking, beluchter, depositor en CIP-lus) op `wpi/gorredijk/lijn1/**`, inclusief receptuurwissel, WAN-uitval met lokale edge-buffer en zero-loss replay.
- **Zo simpel mogelijk op de bus (`minethius`-principe):** één kleine statische binary + enkele regels `config.toml` voor meetwaarden, legacy registers, UPS-status en logging.
- **Geautomatiseerde PLC-koppeling & ZeroTier:** één versleutelde laag-2 overlay in plaats van losse klant-VPN's, met nul open poorten op locatie, fysieke klantschakelaar en read-only Zenoh-ACL's (`**/cmd/**` geblokkeerd).
- **Vacature-match, werkwijze & live meetwaarden:** 1-op-1 gekoppeld aan alle 8 kerntaken uit de functieomschrijving, inclusief een overzichtelijk bijgewerkt web-CV.

## Directe links
- [Open de live SCADA / Zenoh-demo](https://wiegers.barfu.nl/#demo)
- [Management samenvatting (1 minuut)](https://wiegers.barfu.nl/#samenvatting)
- [Vacature-match op alle 8 kerntaken](https://wiegers.barfu.nl/functie.html)
- [Werkwijze & live clustercijfers](https://wiegers.barfu.nl/werkwijze.html)
- [Web-CV 2026 & printweergave](https://wiegers.barfu.nl/cv.html)
