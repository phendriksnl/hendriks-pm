+++
titel = "minethius: alles zo simpel mogelijk op Prometheus én Eclipse Zenoh"
kort = "Eén kleine statische Rust-binary + een paar regels config.toml waarmee elke meetwaarde, /sys-sensor of log zowel op Prometheus (/metrics) als op een Zenoh-bus komt."
status = "Actief, in productie"
afbeelding = "minethius.svg"
alt = "Schema: meetwaarden uit /sys, shell-commando's en logbestanden gaan via één minethius-binary met config.toml naar Prometheus (/metrics) en naar de Zenoh-bus"
rol = "Ontwerp, architectuur en bouw (Rust / Nix)"
stack = ["Rust", "Eclipse Zenoh", "Prometheus", "TOML", "Nix", "musl (x86_64 / aarch64 / armv7)"]
domeinen = ["architectuur", "infra", "embedded"]
scene = "netwerk"
+++
Met **minethius** zet je elke meetwaarde die je met een shell-commando of bestand kunt uitlezen — een temperatuur uit `/sys`, de uitvoer van een script, een regel uit een logbestand — direct op twee plekken tegelijk: klassiek voor **Prometheus** (`GET /metrics`, poort `9110`) én event-gedreven op de **Eclipse Zenoh**-bus.

## Waarom ik dit gebouwd heb
Met `node-exporter` en textfile-collectors kun je wel scrapen, maar niet event-gedreven pushen of reageren op gebeurtenissen. Met losse Zenoh-scripts raak je je Prometheus-integratie weer kwijt. **minethius** combineert beide in één klein proces dat je configureert zonder te programmeren.

## De 5 modi in één `config.toml`
- **HTTP (`GET /metrics`):** altijd actief, zodat bestaande Prometheus-dashboards direct blijven werken.
- **Push / onchange:** publiceer meetwaarden periodiek of alleen bij verandering over Zenoh.
- **Pull (queryable):** maak waarden on-demand opvraagbaar zonder onnodig busverkeer.
- **Sub:** luister naar events op de bus en voer gericht een commando uit.
- **Pijplijnen (`pub → sub → pub`):** verwerk en herpubliceer waarden direct zonder centrale router (peer-to-peer).

Gebouwd als statische `musl`-binary voor `x86_64`, `aarch64` en `armv7` via Nix — zodat hetzelfde binaire pakketje zowel op een server als op een compact ARM-edgebordje draait.
