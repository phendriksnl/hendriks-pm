+++
titel = "Inertia: een interactieve natuurkunde-atlas, volledig in Rust"
kort = "13 simulatiepagina's in 3D en 2D, van kogelbaan en slinger tot lorentzkracht, interferentie en schakelingen, met live grafieken, rekenhulpen, een wiki, oefenvragen en lesroutes voor de middelbare school. Zusterproject van Valentia, op dezelfde Rust-basis."
status = "Live, eerste versie"
url = "https://inertia.barfu.nl"
afbeelding = "inertia.webp"
alt = "Lorentzkracht in 3D in Inertia: een geladen deeltje beschrijft een spiraal in een magnetisch veld"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "WebGL2 (kern-gl)", "SVG", "pulldown-cmark", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "golven"
+++
Natuurkunde gaat over beweging, en beweging zie je slecht in een boek. **[Inertia](https://inertia.barfu.nl)** laat
een verschijnsel tegelijk zien als 3D-scène, als grafiek, als formule en als uitleg, en je kunt aan de knoppen draaien.
Het is bedoeld voor leerlingen en docenten van onderbouw, havo en vwo, gratis in de browser, zonder account en zonder
tracking. De naam komt van *inertie* (traagheid): de neiging van een voorwerp om in beweging te blijven. Het is het
zusterproject van [Valentia](/projecten/valentia/), de scheikunde-atlas.

## Wat het doet
- **Simulaties** (13 pagina's): kogelbaan met luchtweerstand en zwaartekracht van aarde, maan of Mars; krachten en
  resultante in 3D; massa-veersysteem en slinger; lopende en staande golven, interferentie en dopplereffect; lenzen en
  de brekingswet van Snellius; de gaswet met een zuiger; de lorentzkracht op een geladen deeltje; en vijf
  schakelingen, waaronder een spanningsdeler en een niet-ohms lampje.
- **3D en 2D naast elkaar:** WebGL2 voor ruimtelijke situaties, live SVG-grafieken (*x,t*, *v,t*, *y,x*) met een
  marker op het huidige tijdstip, en een energieverdeling die laat zien waar de energie heen gaat.
- **Rekenhulpen** voor kinematica, $F = m \cdot a$, energie en de wet van Ohm, een **wiki** met 12 artikelen,
  **23 oefenvragen** met uitleg en **4 lesroutes** voor de klas.
- **Voor in de les:** zoeken met Ctrl+K, een formulekaart, een bordmodus voor het digibord, en **Deel deze stand**:
  een link die precies de ingestelde situatie opent, bijvoorbeeld een worp met een beginsnelheid van 24 m/s onder 35°.

## Ontwerpkeuzes
- **Alles in Rust:** de gebruikersinterface (Leptos), de 3D-weergave, de grafieken en de rekenkern draaien als
  WebAssembly. Geen three.js, Chart.js of JavaScript-framework.
- **Een rekenkern zonder afhankelijkheden:** `fysica` rekent met vectoren en een Runge-Kutta-integrator (RK4). Daardoor
  kan de slinger ook bij grote uitwijking kloppen (niet-lineair) en krijgt de kogelbaan echte kwadratische
  luchtweerstand. Dezelfde code draait native in de unit tests en in de browser.
- **Een gedeelde renderer:** de WebGL2-renderer uit Valentia is uitgebreid met kegels voor vectorpijlen en met
  dynamische buffers, zodat een bewegend voorwerp en zijn snelheidsvector elk frame verschuiven zonder de hele scène
  opnieuw op te bouwen. Daarna is hij afgesplitst tot de losse crate `kern-gl`.
- **Leerstof als broncode:** artikelen in Markdown met links naar simulaties en kaders voor weetjes, formules en
  examenstof. De leerstof-compiler faalt bij een kapotte link, zodat fouten al bij het bouwen opvallen.
- **Statisch:** geen database en geen server-logica, gewoon een map met bestanden achter Caddy.

Gebouwd samen met een AI-agent, op dezelfde manier als Valentia: ik bepaalde de didactische opzet, de stack en de
kwaliteitseisen; de agent schreef code en een eerste versie van de leerstof. Orbitsimulaties (Kepler,
ontsnappingssnelheid) en offline gebruik staan nog op de lijst.
