+++
titel = "Vitalia: een interactieve biologie-atlas, volledig in Rust"
kort = "Acht interactieve proeven: de cel, van DNA naar eiwit met mutaties, erfelijkheid, natuurlijke selectie, roofdier en prooi, fotosynthese, hart en bloedsomloop en enzymen. Rust als WebAssembly in de browser."
status = "Live, eerste versie"
url = "https://vitalia.barfu.nl"
afbeelding = "vitalia.webp"
alt = "Transcriptie en translatie van DNA naar eiwit in Vitalia"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "SVG", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "netwerk"
+++
Biologie gaat over processen: een gen dat een eiwit wordt, een populatie die verandert. **[Vitalia](https://vitalia.barfu.nl)**
laat die processen stap voor stap lopen, zodat je ze kunt sturen en verstoren. Het is bedoeld voor leerlingen en docenten
van havo en vwo, gratis in de browser, zonder account en zonder tracking.

## Wat het doet
- **Cel:** dierlijke cel, plantencel en bacterie met klikbare organellen en een rekenhulp voor vergroting.
- **DNA en eiwit:** transcriptie en translatie codon voor codon. Bewerk een base en zie of de mutatie stil, missense,
  nonsense of een leesraamverschuiving is.
- **Erfelijkheid** met Punnett-schema's voor één en twee genen, **evolutie** van de berkenspanner over 100 generaties
  (Hardy-Weinberg, met genetische drift) en **roofdier en prooi** volgens Lotka-Volterra met een fasediagram.
- **Fotosynthese** met beperkende factor en compensatiepunt, **hart en bloedsomloop** met hartcyclus en kleppen, en
  **enzymen** volgens Michaelis-Menten met remming en temperatuur- en pH-curves.
- **Wiki** met 20 begrippen, een **quiz** met 16 vragen, vijf **lesroutes**, zoeken met Ctrl+K en een bordmodus.

## Ontwerpkeuzes
- **Rekenkern zonder browsercode:** elk model (`dna`, `evolutie`, `ecologie`, `enzym`, …) is een losse module met
  unit tests; Lotka-Volterra wordt met Runge-Kutta (RK4) geïntegreerd.
- **Eerlijk vereenvoudigd:** waar een model voor de les versimpeld is, zegt de pagina dat erbij.
- **Statisch:** geen database en geen server-logica.

## Een familie van atlassen
Onderdeel van een reeks van negen Nederlandstalige atlassen in dezelfde opzet: [Valentia](/projecten/valentia/) (scheikunde), [Inertia](/projecten/inertia/) (natuurkunde), [Omnia](/projecten/omnia/) (encyclopedie), [Logica](/projecten/logica/) (informatica), [Axiomata](/projecten/axiomata/) (wiskunde), [Sidera](/projecten/sidera/) (astronomie), [Sonoria](/projecten/sonoria/) (muziek) en [Telluria](/projecten/telluria/) (aardrijkskunde).
Elke atlas is gebouwd met een AI-agent. Ik bepaalde de didactische opzet, de stack en de kwaliteitseisen; de agent schreef
code en een eerste versie van de leerstof. De vakinhoud laat ik nog nalezen door docenten.
