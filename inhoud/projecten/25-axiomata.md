+++
titel = "Axiomata: een interactieve wiskunde-atlas, volledig in Rust"
kort = "Tien interactieve proeven: functieplotter, afgeleide, integraal, eenheidscirkel, vectoren, matrices, kansen, rijen, priemgetallen en ruimtemeetkunde, met een eigen formuleparser die symbolisch differentieert. Rust als WebAssembly in de browser."
status = "Live, eerste versie"
url = "https://axiomata.barfu.nl"
afbeelding = "axiomata.webp"
alt = "De afgeleide van x³ − 3x met raaklijn en koorde in Axiomata"
rol = "Idee, ontwerp, bouw en didactische opzet"
stack = ["Rust", "WebAssembly", "Leptos", "SVG", "NixOS", "Caddy"]
domeinen = ["onderwijs", "software"]
scene = "raster"
+++
Wiskunde wordt pas echt als je eraan kunt trekken. **[Axiomata](https://axiomata.barfu.nl)** laat je een formule
typen, een punt verschuiven of een matrix vervormen en meteen zien wat er gebeurt. Het is bedoeld voor leerlingen en
docenten van havo en vwo, gratis in de browser, zonder account en zonder tracking.

## Wat het doet
- **Functieplotter** met schuiven voor parameters $a$, $b$ en $c$; nulpunten en toppen worden numeriek gezocht.
- **Afgeleide:** de koorde draait naar de raaklijn als $h \to 0$. **Integraal:** linker-, rechter-, midden- en
  trapeziumsommen naast de regel van Simpson, met de fout per verdubbeling van $n$.
- **Eenheidscirkel** met exacte waarden, **vectoren** (inproduct, projectie, hoek) en **matrices** die een raster en een
  letter F vervormen, met determinant, eigenwaarden en inverse.
- **Kansen** (binomiaal en de normale benadering), **rijen** (tot de gulden snede), **priemgetallen** (zeef van
  Eratosthenes, ontbinden tot $10^{12}$, Euclides) en **ruimte**: zes veelvlakken met $H - R + Z = 2$.
- **Wiki** met 20 begrippen, een **quiz** met 18 vragen, zes **lesroutes**, zoeken met Ctrl+K en een bordmodus.

## Ontwerpkeuzes
- **Eigen formuletaal:** een parser met impliciete vermenigvuldiging (`2x`, `3(x+1)`), standaardfuncties en
  symbolisch differentiëren. Plotter, afgeleide en integraal gebruiken dezelfde formule.
- **Rekenkern los van de weergave:** de wiskundemodules hangen niet van Leptos af en hebben eigen tests. Elke symbolische
  afgeleide wordt vergeleken met een differentiequotiënt, elke exacte sinuswaarde met de numerieke.
- **Statisch:** geen database en geen server-logica.

## Een familie van atlassen
Onderdeel van een reeks van negen Nederlandstalige atlassen in dezelfde opzet: [Valentia](/projecten/valentia/) (scheikunde), [Inertia](/projecten/inertia/) (natuurkunde), [Omnia](/projecten/omnia/) (encyclopedie), [Logica](/projecten/logica/) (informatica), [Sidera](/projecten/sidera/) (astronomie), [Sonoria](/projecten/sonoria/) (muziek), [Telluria](/projecten/telluria/) (aardrijkskunde) en [Vitalia](/projecten/vitalia/) (biologie).
Elke atlas is gebouwd met een AI-agent. Ik bepaalde de didactische opzet, de stack en de kwaliteitseisen; de agent schreef
code en een eerste versie van de leerstof. De vakinhoud laat ik nog nalezen door docenten.
