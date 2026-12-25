+++
titel = "Interactieve projecten-taxonomie & kennisbank"
kort = "Zelfgebouwde taxonomie-visualizer (iTOL, Tree of Life, Sunburst, Treemap) zonder externe dependencies voor 40 onderling gekoppelde projecten en kennisbomen."
status = "Live (publiek & privé)"
afbeelding = "projecten-taxonomie.webp"
alt = "Circulaire iTOL-weergave van alle projecten, met gekleurde categoriebanden en bogen tussen gekoppelde projecten"
rol = "Ontwerp, datamodel en visualisatie"
stack = ["Python", "SVG / JS", "HTML / CSS", "Flask", "SilverBullet", "Nix"]
domeinen = ["architectuur", "software"]
scene = "sterren"
+++
Met tientallen parallelle projecten op het snijvlak van embedded, RF, infrastructuur en software is een platte lijst al
snel onoverzichtelijk. Daarom bouwde ik een **eigen interactieve taxonomie-visualizer** in de stijl van **iTOL** en de
**Tree of Life** — zonder externe CDN's of JavaScript-frameworks.

- **Publieke kaart (40 projecten):** [leeswerk.barfu.nl/taxonomie](https://leeswerk.barfu.nl/taxonomie)
- **Open leestafel:** [leeswerk.barfu.nl](https://leeswerk.barfu.nl)

## Vier interactieve weergaven
- **iTOL (circulair):** open cirkelboog, orthogonale takken, gekleurde band per categorie, gestippelde uitlijnlijntjes,
  horizontale *cursieve* groepslabels met kniklijntjes en kruisbogen tussen gekoppelde projectnodes.
- **Waaier (Tree of Life):** organische radiale takken met ingekleurde clade-waaiers en statusstippen.
- **Sunburst:** klikbare, zoombare radiale ringen.
- **Treemap:** proportionele vlakkenverdeling per categorie en subtak.

## Eén herbruikbare generator
De visualizer werkt zowel voor het **overkoepelende projectoverzicht** (40 projecten uit `projecten.psv` en `books.psv`,
met een opgeschoonde publieke variant zonder interne links) als voor **afzonderlijke ideeënbomen** zoals de
airsoft-/SkirmTAK-kennisboom (246 knopen in zes domeinen, inclusief afhankelijkheden *vereist / maakt mogelijk*).

Het publieke deel van die airsoftboom (170 knopen) staat als eigen, interactieve versie in het lab: [Taxonomie: een kennisboom als Tree of Life](/lab/taxonomie/), met inzoomen per tak, zoeken en de uitleg van de radiale layout. Het verhaal erachter: [Veldlab: één bron voor een wiki, een boek en een taxonomie](/blog/veldlab-een-bron-voor-wiki-boek-en-taxonomie/).
