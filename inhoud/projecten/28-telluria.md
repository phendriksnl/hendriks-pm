+++
titel = "Telluria: een interactieve atlas voor aardrijkskunde en geologie, volledig in Rust"
kort = "Negen interactieve proeven: platentektoniek, aardbevingen zoeken met seismogrammen, de gesteentekringloop, rivieren, klimaatdiagrammen met Köppen-Geiger, de waterkringloop, Nederland en water, bevolkingspiramides en kaartprojecties. Rust als WebAssembly in de browser."
status = "Live, eerste versie"
url = "https://telluria.barfu.nl"
afbeelding = "telluria.webp"
alt = "Subductie in dwarsdoorsnede met trog en vulkaan in Telluria"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "SVG", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "raster"
+++
Aardrijkskunde speelt zich af op tijdschalen van miljoenen jaren en op afstanden van duizenden kilometers.
**[Telluria](https://telluria.barfu.nl)** laat je de tijd verschuiven en zelf meten: hoe ver een plaat schuift, waar een
aardbeving was, of de dijk het houdt. Het is bedoeld voor leerlingen en docenten van havo en vwo, gratis in de browser,
zonder account en zonder tracking.

## Wat het doet
- **Platen:** divergentie, subductie, botsing en transform in doorsnede, met een tijdschuif en typische snelheden.
- **Aardbevingen:** drie meetstations met seismogrammen; uit het verschil tussen P- en S-golf zoek je het epicentrum,
  en een magnitudevergelijker zet Huizinge naast Roermond.
- **Gesteenten** als toestandsmachine, **rivieren** met het diagram van Hjulström en **klimaatdiagrammen** van acht
  plaatsen met een stapsgewijze bepaling van de Köppen-Geigercode.
- **Waterkringloop** met een emmermodel van de wortelzone, **Nederland en water** (zeespiegelstijging, stormopzet,
  dijkdoorbraak), **bevolkingspiramides** voor de demografische transitie en **kaartprojecties** met cirkels van Tissot.
- Elke proef heeft een opdracht onder *Probeer zelf* die de huidige stand controleert. **Wiki** met 20 begrippen, een
  **quiz** met 18 vragen, vijf **lesroutes**, zoeken met Ctrl+K en een bordmodus.

## Ontwerpkeuzes
- **Pure rekenlogica:** alle modellen staan in modules zonder webafhankelijkheden, elk met unit tests, met bronnen
  erbij (klimaatnormalen 1991–2020, Peel e.a. 2007, Trenberth e.a. 2007).
- **Weergave in SVG** via Leptos.
- **Statisch:** geen database en geen server-logica.

## Een familie van atlassen
Onderdeel van een reeks van negen Nederlandstalige atlassen in dezelfde opzet: [Valentia](/projecten/valentia/) (scheikunde), [Inertia](/projecten/inertia/) (natuurkunde), [Omnia](/projecten/omnia/) (encyclopedie), [Logica](/projecten/logica/) (informatica), [Axiomata](/projecten/axiomata/) (wiskunde), [Sidera](/projecten/sidera/) (astronomie), [Sonoria](/projecten/sonoria/) (muziek) en [Vitalia](/projecten/vitalia/) (biologie).
Elke atlas is gebouwd met een AI-agent. Ik bepaalde de didactische opzet, de stack en de kwaliteitseisen; de agent schreef
code en een eerste versie van de leerstof. De vakinhoud laat ik nog nalezen door docenten.
