+++
titel = "Omnia: een interactieve encyclopedie, volledig in Rust"
kort = "Ruim 10.000 artikelen (17,6 miljoen woorden) met Wikidata-feitenkaarten, een 3D-globe met 6 kaartlagen, het zonnestelsel in 3D, een zoombare tijdlijn, een quiz en eigen dossiers met ingebedde modellen. Alles in Rust als WebAssembly, statisch en zonder tracking."
status = "Live, eerste versie"
url = "https://omnia.barfu.nl"
afbeelding = "omnia.webp"
alt = "Startpagina van Omnia met een draaibare 3D-globe en zoekbalk"
rol = "Idee, ontwerp en bouw"
stack = ["Rust", "WebAssembly", "Leptos", "WebGL2 (eigen renderer)", "pulldown-cmark", "Natural Earth", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "sterren"
+++
Een encyclopedie hoort meer te zijn dan een muur van tekst: een plek waar je kunt lezen, draaien, klikken en verbanden
zien — in de geest van de klassieke multimedia-encyclopedieën, maar dan licht, snel, privacyvriendelijk en helemaal van
nu. **[Omnia](https://omnia.barfu.nl)** is bedoeld voor gezinnen en iedereen die nieuwsgierig is, zonder account,
advertenties of tracking.

## Wat erin zit
- **10.222 artikelen** (17,6 miljoen woorden) uit de Nederlandstalige Wikipedia (*Vital articles, Level 4*), aangevuld
  met Nederlandse onderwerpen en alle **242 landen** uit Natural Earth, geordend in 14 domeinen en 919 Nederlandse
  rubrieken.
- **Schone artikelweergave:** infoboxen, voetnoten en navigatiesjablonen worden vooraf verwijderd; naast elk artikel
  staat een eenduidige **Wikidata-feitenkaart**, met mini-globe voor plaatsen, inhoudsopgave, lightbox en bronvermelding
  met revisielink (CC BY-SA 4.0).
- **Atlas:** een draaibare 3D-globe met 6 kaartlagen — landen, natuurlijk (NASA Blue Marble), werelddelen, inwoners,
  bevolkingsdichtheid en welvaart — plus landkaarten en plaatsen als aanklikbare stippen.
- **Heelal:** het zonnestelsel in 3D met planeetposities uit de JPL Kepler-elementen (1800–2050), grote manen en
  instelbare snelheid.
- **Tijdlijn:** mensen, gebeurtenissen, kunstwerken en bouwwerken op één zoombare en verschuifbare as.
- **Kennisreis:** een quiz van tien vragen uit de feiten zelf, waaronder *Waar ligt …?* op de globe en *Wie werd het
  eerst geboren?*.
- **Eigen dossiers** met ingebedde interactieve modellen, waaronder De Gouden Eeuw, Het oude Egypte, Nederland en het
  water, Dinosaurussen, Vulkanen en aardbevingen, Het menselijk lichaam, Ons zonnestelsel, Naar de maan en Het weer en
  het klimaat.

## Ontwerpkeuzes
- **Alles in Rust:** een eigen importprogramma (`omnia-import`) haalt de artikelen en Wikidata-feiten vooraf op, schoont
  de HTML op via een whitelist en bouwt een compacte statische dataset (182 MB JSON). De app (Leptos CSR) en de
  3D-renderer (`kern-gl`, hergebruikt en uitgebreid vanuit [Valentia](/projecten/valentia/)) draaien als één
  WebAssembly-module van ~430 kB (gzip).
- **Privacy als uitgangspunt:** er draait geen database en er zijn geen cookies of trackers. Op de server worden
  Wikimedia Commons-beelden opgehaald via een eigen Caddy-proxy (`/wm/`) die `X-Forwarded-For`, `X-Real-IP` en cookies
  stript.
- **Geen ongefilterde live-inhoud:** geen "meest gelezen"-lijsten, zodat Omnia geschikt blijft voor het hele gezin.
- **Eigen dossiers als broncode:** Markdown-bestanden met `[[Artikel]]`-links en ingebedde modellen (`globe`,
  `globe-laag`, `heelal`, `tijdlijn`). Een controlescript verifieert alle links en Commons-bestanden.
