+++
titel = "Valentia: een interactieve scheikunde-atlas, volledig in Rust"
kort = "Periodiek systeem, 81 moleculen en 9 kristalroosters in 3D, met een wiki van 45 artikelen, rekenhulpen, oefenvragen en lesroutes voor de middelbare school. UI, 3D-renderer en rekenkern zijn allemaal Rust, als WebAssembly in de browser."
status = "Live, eerste versie"
url = "https://valentia.barfu.nl"
afbeelding = "valentia.webp"
alt = "Cafeïne als 3D-bal-stokmodel in Valentia"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "WebGL2 (eigen renderer)", "pulldown-cmark", "RDKit", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "sterren"
+++
Scheikunde gaat over dingen die je niet kunt zien: atomen, bindingen, roosters. In een boek staan ze plat op papier.
**[Valentia](https://valentia.barfu.nl)** maakt ze driedimensionaal en klikbaar, en zet er de uitleg, de rekenhulpen en
de oefenvragen direct naast. Het is bedoeld voor leerlingen en docenten van onderbouw, havo en vwo, gratis in de browser,
zonder account en zonder tracking. De naam komt van *valentie*: het aantal bindingen dat een atoom kan aangaan.

## Wat het doet
- **Periodiek systeem** met kleuring naar elke eigenschap (elektronegativiteit, atoomstraal, ionisatie-energie,
  dichtheid …), een temperatuurschuif die laat zien wat vast, vloeibaar of gas is, en een **3D-trendlandschap** waarin
  periodieke trends letterlijk pieken en dalen worden.
- **Elementen**: een 3D-schillenmodel met draaiende elektronen, alle gegevens, de ionisatie-energieën als staafdiagram
  (de sprongen tussen de schillen zie je meteen) en een eigen Nederlandse uitleg.
- **Moleculen** met echte 3D-geometrie in vier weergaven. Leerlingen meten zelf bindingslengtes, bindingshoeken en
  torsiehoeken, en kleuren naar partiële lading om te zien waarom water polair is.
- **Kristalroosters**: ion-, metaal-, atoom- en molecuulroosters, waaronder ijs met waterstofbruggen.
- **Wiki** met 45 artikelen waarin 3D-modellen in de tekst staan, en **Test jezelf** met 196 vragen.
- **Rekenhulpen** (molaire massa, kloppend maken, mol, pH), **oefenen** in vijf spelvormen en **lesroutes** voor de klas,
  waaronder een rondgang langs het periodiek systeem in de geest van *De elementen* van Theodore Gray: bij elk element
  zoek je een voorwerp om je heen.

## Ontwerpkeuzes
- **Alles in Rust:** de gebruikersinterface (Leptos), de 3D-weergave en alle berekeningen draaien als één
  WebAssembly-module van ongeveer 450 kB (gzip). Geen three.js of JavaScript-framework.
- **Eigen WebGL2-renderer:** instanced bollen, cilinders en kubussen met één belichtingsshader en diepte-verduistering,
  een orbit-camera met touch, aanklikken via straal-bol-snijding, en alleen tekenen als er iets verandert. De renderer
  kent geen scheikunde, zodat hij later ook een astronomie-atlas kan aandrijven.
- **Een rekenkern zonder afhankelijkheden:** reactievergelijkingen kloppend maken is lineaire algebra: de nulruimte van
  de atoommatrix, met exacte breuken in plaats van floats. De roosters worden in de browser opgebouwd. Voor ijs geeft een
  Euler-circuit door het zuurstofnetwerk elke zuurstof precies twee waterstofatomen (de ijsregels).
- **Leerstof als broncode:** artikelen in Markdown en gegevens in JSON. Een eigen compiler controleert elke link, elk
  ingebed 3D-model en elke quizvraag, en de build faalt als er iets niet klopt. Moleculegeometrie en ladingen worden één
  keer met RDKit berekend.
- **Deelbaar voor docenten:** elke weergave heeft een eigen link (bijvoorbeeld water met ladingskleuring en labels), er is
  een bordmodus voor het digibord, en elk 3D-model kan als afbeelding opgeslagen worden voor een dia of toets.
- **Statisch:** geen database en geen server-logica. Het draait als een set bestanden in een NixOS-container achter
  Caddy en kan net zo goed op een schoolserver.

## Een familie van atlassen
Valentia was de eerste. De renderer is inmiddels een losse, gedeelde Rust-crate (`kern-gl`) met meshes,
shaders, instancing, een globe, dynamische vectoren en deeltjes, en selectie en metingen. Daarop draaien ook
[Inertia](/projecten/inertia/) (natuurkunde) en [Omnia](/projecten/omnia/) (encyclopedie). Ernaast staan zes
lichtere atlassen in dezelfde opzet, met SVG in plaats van 3D: [Logica](/projecten/logica/) (informatica),
[Axiomata](/projecten/axiomata/) (wiskunde), [Sidera](/projecten/sidera/) (astronomie),
[Sonoria](/projecten/sonoria/) (muziek en akoestiek), [Telluria](/projecten/telluria/) (aardrijkskunde en geologie)
en [Vitalia](/projecten/vitalia/) (biologie). Elk heeft acht tot twaalf interactieve proeven, een wiki, een quiz en
lesroutes, en ze zijn allemaal live.

Gebouwd in één lange sessie samen met een AI-agent: ik bepaalde de didactische opzet, de stack en de kwaliteitseisen;
de agent schreef code en een eerste versie van de leerstof, die de compiler vervolgens controleerde. De feiten laat ik
nog nalezen door een docent scheikunde.
