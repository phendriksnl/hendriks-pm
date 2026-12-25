+++
titel = "spil & Tactical Edge Deck: embedded SurrealDB en mobiele NixOS edge-gateway"
kort = "Twee eigen Rust/NixOS-bouwstenen: een persoonlijke hub in één binary met embedded SurrealDB en replay-log, plus een modulaire NixOS edge-gateway op microSD met wisselbare profielen."
status = "Actief, in ontwikkeling"
afbeelding = "spil-edge.svg"
alt = "Schema: spil als één Rust-binary met egui, embedded SurrealDB, replay-log en Zenoh-ingest, gekoppeld via Zenoh aan het Tactical Edge Deck met schakelbare NixOS-profielen"
rol = "Architectuur, ontwerp en bouw"
stack = ["Rust", "SurrealDB (SurrealKV)", "egui", "Eclipse Zenoh", "NixOS Flakes", "ZeroTier", "PipeWire / SDR"]
domeinen = ["architectuur", "software", "infra"]
scene = "raster"
+++
Twee projecten waarin dezelfde bouwfilosofie terugkomt: **zo min mogelijk bewegende delen, één schone deploy-eenheid en volledige reproduceerbaarheid**.

## 1. `spil` — persoonlijke hub in één binary
Een centrale hub bovenop Stalwart voor mail, contacten, agenda's, bookmarks, CRM, projecten en nieuwsstromen (Zenoh).
- **Eén statische Rust-binary** met ingebedde **SurrealDB (SurrealKV)** en een `egui`-interface.
- **Event- en replay-log (`change_log`/`seq`):** ontdubbeling, revisies, bewaartermijnen en realtime Zenoh-ingest (`p2000/**`, RSS/nieuwsbronnen).
- Fase 1 (fundament) en fase 2 (nieuws + Zenoh) zijn gebouwd; CRM, projecten en Stalwart-koppeling volgen in vervolgfasen.

## 2. `Tactical Edge Deck` — mobiele NixOS edge-gateway
Een modulair, declaratief **NixOS-flake** platform vanaf een microSD-kaart (nu op een Steam Deck `x86_64`, met de interne SSD onaangeroerd; ontworpen om 1-op-1 mee te verhuizen naar de **Flipper One** op `aarch64` RK3576).
- **Live schakelbare profielen** (`flipper-mode <modus>`):
  - `basis`: ZeroTier, Eclipse Zenoh (`zenohd`), EdgeLinkd (flows), Caddy en `ttyd`.
  - `dev`: Rust, NeoVim/tmux en LLM-agents (`claude-code`, `opencode`, `ori`).
  - `airsoft`: RTL-SDR met 16 PMR446-kanalen → PipeWire → Mumble, VAD/STT en mesh-bridge (Meshtastic/MeshCore/Reticulum).
  - `rf` / `nettool`: `rtl_433`, `multimon-ng`, Kismet, `tcpdump` en `tshark`.
  - `audio` en `usb-boot`: lossless audio via Bluetooth LDAC of de Deck als USB-boot-/NCM-reddingsschijf met NAT naar ZeroTier.
