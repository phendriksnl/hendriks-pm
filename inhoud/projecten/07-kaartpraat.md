+++
titel = "Kaartpraat: de kaart van Nederland als ingang voor contact"
kort = "Een kaart met wat er in je buurt gebeurt, met achter elke plek, elk evenement en elke interesse een Matrix-chatroom."
status = "In ontwikkeling, openbare testfase"
url = "https://kaartpraat.nl"
afbeelding = "kaartpraat.webp"
rol = "Ontwerp, architectuur en bouw"
stack = ["Rust", "egui/WASM", "Leptos", "axum", "SurrealDB", "Matrix (Tuwunel)", "PMTiles", "NixOS"]
domeinen = ["software", "architectuur"]
scene = "netwerk"
+++
Kaartpraat brengt mensen met elkaar in contact **rond een plek**: je dorp, je stad, of een evenement in de buurt.
De kaart is de ingang. Achter elke plek, elk evenement en elke gedeelde interesse zit een chatroom. Die rooms zijn
gewone Matrix-rooms, dus wie een clubje gevonden heeft, praat daarna gewoon verder met een Matrix-app zoals
Element op de telefoon.

## Wat het doet
- **Kaart en evenementen:** evenementen en korte oproepen ("geo-drops") op de kaart, met "ik kom ook", filters,
  favoriete plaatsen, foto's, routes en een overzicht "Voor jou" met wat er dichtbij gebeurt.
- **Chat:** rooms per gebied, per evenement en per interesse, ook per provincie en gemeente. Je kunt als gast
  meteen meepraten en later lid worden met een wachtwoord; leden kunnen elkaar privéberichten sturen.
- **Groepjes en uitjes:** een besloten room per groepje, met eigen planning van uitjes.

## Ontwerpkeuzes
- **Privacy als harde eis:** de kaart toont aantallen per gebied, nooit personen. Uit niets mag iemands exacte
  locatie of verplaatsing af te leiden zijn. Geüploade foto's worden op de server opnieuw gecodeerd, zodat
  EXIF-gegevens zoals GPS-locatie verdwijnen.
- **Moderatie vanaf het begin:** een meldknop, een moderatorscherm, een woordfilter en een spamlimiet die zelf
  meldingen aanmaakt. Het platform is 16+ en de moderatie is er actief op gericht contact tussen volwassenen en
  minderjarigen tegen te gaan.
- **Eigen kaartmateriaal:** vectortegels van Nederland in één PMTiles-bestand, maandelijks ververst, zodat de
  servers van OpenStreetMap niet belast worden. Gebiedsgrenzen komen van het Kadaster, aangevuld met BAG- en
  postcodegegevens.
- **Eén Rust-codebasis:** de app is egui gecompileerd naar WebAssembly (met een lichtere Leptos-versie ernaast), de
  server is axum met een ingebedde SurrealDB. Een eigen appservice koppelt die aan de Matrix-homeserver Tuwunel.
  De WASM-bundel is met `wasm-opt` en brotli teruggebracht van 4,7 MB (gzip) naar 2,8 MB (brotli).
- **Uitrol:** alles draait in één NixOS-container, beschreven als NixOS-module in de flake van het project.

Gebouwd in fases, elk met een functioneel en technisch ontwerp vooraf, samen met een AI-agent (zie
[Een AI-agent laten bouwen en uitrollen](/blog/nix-en-een-ai-agent/)). Het is de opvolger van een eerdere
proef met een kaart en regionale chat.
