+++
titel = "Sidera: een interactieve astronomie-atlas, volledig in Rust"
kort = "Negen interactieve proeven: planeetbanen en de perkenwet, de derde wet van Kepler, maanfasen, seizoenen, een sterrenkaart, het HR-diagram, de schaal van het heelal, roodverschuiving en getijden. Rust als WebAssembly in de browser."
status = "Live, eerste versie"
url = "https://sidera.barfu.nl"
afbeelding = "sidera.webp"
alt = "De baan van komeet Halley met de perkenwet in Sidera"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "SVG", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "sterren"
+++
Het heelal is te groot en te traag om te zien bewegen. **[Sidera](https://sidera.barfu.nl)** versnelt de tijd en
maakt de schaal hanteerbaar: je ziet een komeet versnellen bij de zon en de maan van fase wisselen. Het is bedoeld voor
leerlingen en docenten van havo en vwo, gratis in de browser, zonder account en zonder tracking.

## Wat het doet
- **Banen:** ellipsen met de zon in een brandpunt, het bestreken vlak van de perkenwet en de snelheid uit de
  vis-viva-vergelijking, voor acht planeten en komeet Halley.
- **Omlooptijd:** $T^2 = a^3/M$ op logaritmische assen met de gemeten waarden van de planeten.
- **Maanfasen** en **seizoenen** voor elke datum en breedtegraad: zonshoogte, daglengte en de schaduw van een paal.
- **Sterrenhemel** met 64 heldere sterren en elf sterrenbeelden, een **HR-diagram** met Stefan-Boltzmann en de wet van
  Wien en de levensloop van een ster, de **schaal** van mens tot waarneembaar heelal, **roodverschuiving** met de wet van
  Hubble en **getijden** met spring- en doodtij.
- **Wiki** met 22 begrippen, een **quiz** met 18 vragen, vijf **lesroutes**, zoeken met Ctrl+K en een bordmodus.

## Ontwerpkeuzes
- **Modellen los van de weergave:** de berekeningen staan in eigen modules met unit tests; de weergave is Leptos met SVG.
- **Eerlijk vereenvoudigd:** waar een model afrondt (een cosinus voor de declinatie van de zon, vuistregels voor de
  levensduur van sterren) zegt de pagina dat erbij.
- **Statisch:** geen database en geen server-logica.

## Een familie van atlassen
Onderdeel van een reeks van negen Nederlandstalige atlassen in dezelfde opzet: [Valentia](/projecten/valentia/) (scheikunde), [Inertia](/projecten/inertia/) (natuurkunde), [Omnia](/projecten/omnia/) (encyclopedie), [Logica](/projecten/logica/) (informatica), [Axiomata](/projecten/axiomata/) (wiskunde), [Sonoria](/projecten/sonoria/) (muziek), [Telluria](/projecten/telluria/) (aardrijkskunde) en [Vitalia](/projecten/vitalia/) (biologie).
Elke atlas is gebouwd met een AI-agent. Ik bepaalde de didactische opzet, de stack en de kwaliteitseisen; de agent schreef
code en een eerste versie van de leerstof. De vakinhoud laat ik nog nalezen door docenten.
