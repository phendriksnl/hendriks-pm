+++
titel = "TAK-server en live dashboard voor mijn airsoftteam"
kort = "Een eigen TAK-server voor ATAK op de telefoons van mijn airsoftteam, met een live kaartdashboard in Rust/WASM, een commandopost, spraak en een koppeling met Meshtastic."
status = "Opgevolgd door SkirmTAK (december 2026)"
afbeelding = "atak-kaart.webp"
alt = "Patrick in airsoft-uitrusting met een replica-geweer voor een oude legervrachtwagen"
rol = "Opzet, architectuur en eigen software"
stack = ["ATAK / Cursor on Target", "SkirmTAK", "Rust", "egui/WASM", "MediaMTX", "Mumble", "Meshtastic", "RTL-SDR / PMR446"]
domeinen = ["software", "infra"]
scene = "netwerk"
+++
> **Opgevolgd door [SkirmTAK](/projecten/skirmtak/):** sinds december 2026 draait ons team [PewPatrol](https://pewpatrol.nl)
> niet meer op losse OpenTAKServer- en RabbitMQ-containers, maar op mijn eigen open-source Rust-server
> **[SkirmTAK](https://skirmtak.com)** ([GitHub](https://github.com/phendriksnl/skirmtak), [blogpost](/blog/skirmtak-van-teamtool-naar-een-binary/)).
> Deze pagina beschrijft de oorspronkelijke opzet waar dat uit is gegroeid.

Mijn hobby is airsoft: een tactisch teamspel met replica's die plastic kogeltjes schieten. Ik speel in een
klein team met vrienden. Wat het spel interessant maakt, is samenwerken: wie staat waar, waar zit de tegenstander,
wie heeft hulp nodig. Daar is professionele software voor: **ATAK** (Android Team Awareness Kit), oorspronkelijk
ontwikkeld voor defensie en hulpdiensten, met een civiele versie die iedereen mag gebruiken. Ik heb er een complete
eigen omgeving omheen gebouwd.

<figure class="foto">
<img src="/img/airsoft.webp" alt="Patrick in multicam-uitrusting met draagvest, beschermbril, blauwe teamband en een replica-geweer, voor een oude legervrachtwagen" width="720" height="960" loading="lazy">
<figcaption>Op het speelveld, met de blauwe band van het team.</figcaption>
</figure>

## Hoe het in elkaar zit
- **TAK-server:** OpenTAKServer in een container in mijn homelab. Telefoons verbinden met TLS en een eigen
  clientcertificaat per speler. De ruwe TCP-poorten lopen via de Caddy-voordeur in de cloud, zodat er thuis geen
  poort open hoeft.
- **Live dashboard:** een eigen Rust-workspace. De server leest de berichten van de TAK-server (Cursor on Target)
  via RabbitMQ en houdt de stand bij: spelers met hun spoor, markers, tekeningen, chat en alarmen. Een
  egui-webapp in WebAssembly toont dat op een luchtfoto-kaart van PDOK. Toeschouwers kunnen meekijken, met een
  instelbare **vertraging**, zodat tegenstanders niet live kunnen spieken. Privéberichten worden nooit getoond.
- **Commandopost:** dezelfde webapp als bureaubladomgeving voor de spelleiding, achter single sign-on, met chat,
  markers, zones en omroepberichten naar alle spelers, en een logboek.
- **Spraak en video:** een Mumble-server waarop spelers inloggen met hun TAK-account, en dronebeelden via MediaMTX
  die als venster in het dashboard verschijnen.
- **Meshtastic/LoRa:** waar geen mobiel bereik is, gaan posities en berichten over het LoRa-mesh, via een eigen
  kanaal voor het team.
- **Simulator:** een eigen simulator speelt een compleet spel na (twee teams, chat, markers, alarmen, en een
  privébericht dat níet zichtbaar mag worden). Zo kon ik het dashboard testen zonder dat er iemand het veld op
  hoefde.

## Wat ik onderweg leerde
- **Oude hardware heeft harde grenzen.** Het begon met de vraag of ATAK op een oude, robuuste Caterpillar-telefoon
  kon draaien. Na onderzoek naar de broncode, de minimale Android-versies en de CPU-architecturen was het antwoord
  nee: ATAK en de Meshtastic-plugin vragen om een nieuwere Android dan dat toestel heeft. Dat is netjes vastgelegd,
  samen met betaalbare alternatieven.
- **Beveiliging van een server die je niet zelf schreef.** Ik heb het servercertificaat opnieuw laten ondertekenen
  met de juiste naam en een videolek gedicht. Verder heb ik RabbitMQ dichtgezet, op de standaardgebruiker na
  waar de software zelf van afhangt. Een bekende beperking staat in de documentatie: de server controleert geen
  ingetrokken certificaten.
- **Spelregels zijn ook eisen.** De vertraging voor toeschouwers en het verbergen van privéberichten komen niet
  uit de techniek, maar uit fair play. Het simulatorspel controleert dat een privébericht nooit op het dashboard
  verschijnt.
