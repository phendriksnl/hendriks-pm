+++
titel = "R&D: Zenoh-architectuur, declaratieve updates & autonome bouwstenen"
kort = "Diepere architectuurverkenningen rond gedistribueerde besturing: zenoh-datafabric, ZenNix (staging/diff/rollback), veldsysteem (AMP RTOS + Linux), zenohunison en ptt-zenoh."
status = "R&D / Ontwerp & verkenning"
afbeelding = "zennix-generaties.webp"
alt = "ZenNix-demo: het venster Generaties toont per commit een NixOS-generatie met de bijbehorende wijzigingen, zoals een nieuwe shell en SSH-sleutel"
rol = "Systeemarchitectuur & R&D"
stack = ["Eclipse Zenoh", "Rust", "ZeroTier", "NixOS", "NuttX RTOS (AMP)", "WebAssembly", "Modbus / CAN"]
domeinen = ["architectuur", "embedded", "infra"]
scene = "netwerk"
+++
Naast werkende productiediensten verken ik gericht architecturen voor de volgende stap in gedistribueerde edge- en besturingssystemen. Bewust gemarkeerd als **R&D en ontwerpverkenning** — pas in productie zodra een concept zich in de praktijk bewijst.

## De vijf verkenningen
- **`zenoh-datafabric`:** gedeelde Rust-busbibliotheek over ZeroTier met een vaste sleutelruimte (`stream/`, `taak/`, `fabric/levend/`, `brug/`), *query-then-subscribe* (replay + live in één stroom), liveliness-tokens, event sourcing in SurrealDB en bruggen naar MQTT, AMQP en **Modbus/CAN**.
- **`ZenNix`:** het OpenWrt-configuratiemodel (UCI/ubus/LuCI) vertaald naar NixOS + Zenoh + Rust: **staging → diff → commit → atomische rollback** en declaratief groepsbeleid zonder configuratiedrift.
- **`veldsysteem`:** **AMP-architectuur** (Asymmetric Multi-Processing) waarbij een hard real-time RTOS (**NuttX**) op de kleine kern strikt gescheiden naast Linux/Zenoh op de grote kern draait, verbonden via RPMsg — dezelfde veiligheidsscheiding als een Safety-PLC naast een edge-IPC.
- **`zenohunison`:** content-addressed WebAssembly-functies (SHA-256) verspreid via Zenoh, met een flow-editor en een **Lustre-achtige deterministische klok**.
- **`ptt-zenoh`:** serverloze P2P spraak & chat over Zenoh + ZeroTier om QoS-gedrag direct in de praktijk te beheersen (`Drop` + `RealTime` voor audio naast `Block` voor betrouwbare berichten).
