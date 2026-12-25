+++
titel = "Sonoria: een interactieve atlas van muziek en akoestiek, volledig in Rust"
kort = "Negen proeven die je ook hoort: golven, boventonen en Fourier-synthese, toonladders, akkoorden, stemmingen, een ritmesequencer, staande golven, decibel en gehoor. Rust als WebAssembly met Web Audio in de browser."
status = "Live, eerste versie"
url = "https://sonoria.barfu.nl"
afbeelding = "sonoria.webp"
alt = "Fourier-synthese van een zaagtand met tien harmonischen in Sonoria"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "SVG", "Web Audio", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "golven"
+++
Muziek is natuurkunde die je hoort. **[Sonoria](https://sonoria.barfu.nl)** laat een geluid tegelijk zien als golf
en spectrum, en laat het horen. Het is bedoeld voor leerlingen en docenten muziek en natuurkunde, gratis in de browser,
zonder account en zonder tracking. Geluid start pas na een klik en staat standaard zacht.

## Wat het doet
- **Golf en frequentie:** periode, golflengte en de dichtstbijzijnde noot met afwijking in cent.
- **Boventonen:** Fourier-synthese met tien harmonischen. Het geluid gebruikt dezelfde coëfficiënten als de tekening,
  zodat je hoort dat de toonhoogte blijft en alleen de klankkleur verandert.
- **Toonladders, intervallen en akkoorden** met akkoordherkenning van zelf aangeklikte tonen, ook in omkering.
- **Stemmingen:** gelijkzwevend, rein en pythagoreïsch naast elkaar in cent, met zwevingen en de komma's.
- **Ritme:** een stapsequencer met vier sporen en zestien stappen, met een deellink. Verder **staande golven** in snaar
  en pijp, **decibel** (optellen, afstandswet, blootstellingstijd) en **gehoor** met A-weging volgens IEC 61672.
- **Wiki** met 24 begrippen, een **quiz** met 18 vragen, vijf **lesroutes**, zoeken met Ctrl+K en een bordmodus.

## Ontwerpkeuzes
- **Rekenen en klinken uit één bron:** akoestiek, muziektheorie en Fourier staan in losse Rust-modules met unit tests;
  een dunne laag zet dezelfde getallen om naar Web Audio (`PeriodicWave`).
- **Veilig voor de klas:** een hoofdvolume in de kopbalk en een knop *Stil* die alle tonen stopt.
- **Statisch:** geen database en geen server-logica.

## Een familie van atlassen
Onderdeel van een reeks van negen Nederlandstalige atlassen in dezelfde opzet: [Valentia](/projecten/valentia/) (scheikunde), [Inertia](/projecten/inertia/) (natuurkunde), [Omnia](/projecten/omnia/) (encyclopedie), [Logica](/projecten/logica/) (informatica), [Axiomata](/projecten/axiomata/) (wiskunde), [Sidera](/projecten/sidera/) (astronomie), [Telluria](/projecten/telluria/) (aardrijkskunde) en [Vitalia](/projecten/vitalia/) (biologie).
Elke atlas is gebouwd met een AI-agent. Ik bepaalde de didactische opzet, de stack en de kwaliteitseisen; de agent schreef
code en een eerste versie van de leerstof. De vakinhoud laat ik nog nalezen door docenten.
