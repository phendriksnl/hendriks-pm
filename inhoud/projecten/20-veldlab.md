+++
titel = "Veldlab en Het Veldboek: één bron voor wiki, boek en ideeënboom"
kort = "Alle airsoftprojecten in één monorepo, waaruit een doorzoekbare wiki, een PDF-boek van 140 pagina's, een kennisboom van 230 ideeën en een interactieve taxonomie worden gebouwd, met een lekcontrole die bewaakt wat gedeeld mag worden."
status = "Live (besloten voorkant voor het veld, intern overzicht)"
rol = "Initiatief, informatiearchitectuur, tooling en tekst"
stack = ["Python", "Pandoc", "XeLaTeX", "Markdown", "JSON", "SVG / JS", "git filter-repo", "Caddy", "Nix"]
domeinen = ["architectuur", "software"]
scene = "sterren"
+++
Rond [SkirmTAK](/projecten/skirmtak/) ontstond in een paar weken een dozijn projecten: veldhardware, radio en LoRa,
3D-scans van airsoftvelden, velden als data, wallboards. Veldlab brengt ze samen, zodat ik ze kan uitleggen aan
veldleiding, teamgenoten en vrienden zonder alles meerdere keren bij te houden.

## Wat het is
- **Eén monorepo** voor alle kleine projecten, met hun volledige git-geschiedenis (`git filter-repo`, herhaalbaar
  zodat oude repo's tijdens de overgang kunnen blijven meedraaien). Publieke projecten met releases blijven
  zelfstandig en zitten erin als submodule.
- **Het Veldboek:** Markdown-hoofdstukken, via Pandoc en XeLaTeX een PDF van 140 pagina's over SkirmTAK, radio en mesh,
  velden in 3D, veldhardware, bouwstenen en de toekomst. Een schrijfwijzer legt vast wat er wel en niet in mag.
- **De wiki:** uit dezelfde hoofdstukken, elke paragraaf een pagina, 66 begrippen die automatisch gelinkt worden,
  projectpagina's met terugverwijzingen en de hele ideeënboom, met zoeken over alles.
- **De kennis- en ideeënboom:** één JSON-bron van 246 ideeën in zes domeinen, waarin de bomen van losse projecten
  samenkomen. Daaruit komen een uitklapbare boom, de wiki-pagina's en de taxonomie.
- **Twee zones:** een besloten voorkant voor het veld (3D-scans, inmeetpagina's voor GPS op de telefoon,
  ATAK-datapakketten, het boek) en een intern overzicht met live status van alle sites.
- **Lekcontrole:** bij elke bouw worden de wiki en de publieke data doorzocht op interne adressen, paden en namen; een
  treffer stopt de bouw.

## Zelf proberen
- [Taxonomie: een kennisboom als Tree of Life](/lab/taxonomie/): het publieke deel van de boom, interactief.
- [Veldlab: GPS-inmeten en LoRa-zendtijd](/lab/veld/): twee rekenmodellen uit het veldwerk.
- [De blogpost](/blog/veldlab-een-bron-voor-wiki-boek-en-taxonomie/) over de opzet en de lessen.
