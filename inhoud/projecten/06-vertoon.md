+++
titel = "vertoon: narrowcasting in Rust"
kort = "Eigen narrowcasting-platform: een editor in de browser, een server en spelers voor schermen en framebuffers."
status = "In ontwikkeling"
afbeelding = "vertoon.webp"
alt = "Een vertoon-speler toont een pagina met begroeting, uitleg, temperatuur en een rode nieuwsbalk onderin"
stack = ["Rust", "actix-web", "egui", "WebAssembly", "tiny-skia", "ffmpeg"]
domeinen = ["architectuur", "software"]
scene = "raster"
+++
Narrowcasting stond al vroeg in mijn loopbaan centraal (de event-driven wachtrijschermen bij Infomedics). vertoon
is een eigen, moderne versie: een editor als "PowerPoint voor schermen" (egui, als WASM in de browser), een server
met planning en live data via websockets en TCP/UDP, en spelers die als webpagina of als klein native programma op
de framebuffer van een Linux-apparaat draaien (x86_64, aarch64 en armv7).
