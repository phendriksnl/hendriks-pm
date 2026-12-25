+++
titel = "Logica: een interactieve informatica-atlas, volledig in Rust"
kort = "Van een bit naar een processor: logische poorten, opteller, geheugen, een schakelingenbouwer, een 8-bits CPU, pseudocode stap voor stap, netwerken en datastructuren, met wiki, quiz en lesroutes. Rust als WebAssembly in de browser."
status = "Live, eerste versie"
url = "https://logica.barfu.nl"
afbeelding = "logica.webp"
alt = "De schakelingenbouwer in Logica met twee bronnen, een XOR- en een AND-poort"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "SVG", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "netwerk"
+++
Hoe een computer rekent, zie je niet: het gebeurt in miljarden schakelaars. **[Logica](https://logica.barfu.nl)** maakt
die schakelaars zichtbaar en klikbaar, van één poort tot een kleine processor. Het is bedoeld voor leerlingen en docenten
informatica in havo en vwo, gratis in de browser, zonder account en zonder tracking.

## Wat het doet
- **Poorten** (AND, OR, XOR, NOT, NAND, NOR, XNOR) met schakelaars en een klikbare waarheidstabel, een **half- en
  volledige opteller**, een **flipflop** en een **8-bits register**, en **bits & bytes** in binair en hexadecimaal.
- **Schakelingenbouwer:** blokken slepen, draden trekken, een klok en een display. Een losse ingang geeft `?`,
  terugkoppeling wordt geweigerd, en *Delen* zet de hele schakeling in een link.
- **CPU:** een 8-bits accumulatormachine met 16 bytes RAM en acht instructies; elke stap toont PC, IR, ACC en de
  overdrachtsvlag. Ernaast een interpreter voor eenvoudige **Nederlandse pseudocode** (`zolang … einde`).
- **Algoritmen** stap voor stap (bubbel- en selectiesortering, Dijkstra), een **subnetrekenaar** met een pakket dat via
  switches en een router reist, en **datastructuren** (stack, queue, binaire zoekboom).
- **Wiki** met 18 begrippen, een **quiz** met 16 vragen, vijf **lesroutes**, zoeken met Ctrl+K en een bordmodus.

## Ontwerpkeuzes
- **Alles in Rust:** gebruikersinterface (Leptos), schema's (SVG) en simulatie draaien als één WebAssembly-module.
- **Een echte simulator, geen animatie:** de bouwer rekent de schakeling door; de CPU en de pseudocode-interpreter
  stoppen na 256 stappen, zodat een oneindige lus de pagina niet laat hangen.
- **Statisch:** opslaan gebeurt in de browser (localStorage), er is geen server voor leerlinggegevens.

## Een familie van atlassen
Onderdeel van een reeks van negen Nederlandstalige atlassen in dezelfde opzet: [Valentia](/projecten/valentia/) (scheikunde), [Inertia](/projecten/inertia/) (natuurkunde), [Omnia](/projecten/omnia/) (encyclopedie), [Axiomata](/projecten/axiomata/) (wiskunde), [Sidera](/projecten/sidera/) (astronomie), [Sonoria](/projecten/sonoria/) (muziek), [Telluria](/projecten/telluria/) (aardrijkskunde) en [Vitalia](/projecten/vitalia/) (biologie).
Elke atlas is gebouwd met een AI-agent. Ik bepaalde de didactische opzet, de stack en de kwaliteitseisen; de agent schreef
code en een eerste versie van de leerstof. De vakinhoud laat ik nog nalezen door docenten.
