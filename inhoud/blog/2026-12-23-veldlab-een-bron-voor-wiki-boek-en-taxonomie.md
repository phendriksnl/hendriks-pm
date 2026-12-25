+++
titel = "Veldlab: één bron voor een wiki, een boek en een taxonomie"
datum = "2026-12-23"
samenvatting = "Een dozijn airsoftprojecten, honderden ideeën en meerdere AI-sessies die tegelijk werken: hoe ik er één monorepo van maakte waaruit een doorzoekbare wiki, een PDF-boek van 140 pagina's en een interactieve taxonomie worden gebouwd, met een lekcontrole die bewaakt wat gedeeld mag worden."
afbeelding = "veldboek.webp"
alt = "Drie pagina's uit Het Veldboek: de titelpagina, de inhoudsopgave en een pagina met een schermafbeelding"
tags = ["Documentatie", "Pandoc", "LaTeX", "Datavisualisatie", "Airsoft", "SkirmTAK", "Monorepo"]
scene = "sterren"
+++
Wat begon als een TAK-server voor ons airsoftteam, is in een paar weken uitgegroeid tot een dozijn projecten:
[SkirmTAK](/projecten/skirmtak/) zelf, veldhardware, radio en LoRa, 3D-scans van velden, kaarten van velden als data,
wallboards voor de commandopost. Elk project had zijn eigen repo, zijn eigen README en zijn eigen ideeënlijst. En omdat
ik veel van dit werk samen met AI-agents doe, werkten er soms vier sessies tegelijk aan verschillende hoeken.

Dat ging goed tot het moment dat ik het aan anderen wilde uitleggen. Veldleiding, teamgenoten, vrienden die ook met
SDR's spelen: niemand gaat twaalf repo's doorlezen. Ik wilde één boek om te delen, één plek om in te zoeken, en één
overzicht van alle ideeën. Zonder dat ik alles drie keer moet bijhouden.

## Eén bron, drie uitvoeren
De oplossing heet **Veldlab** en is vooral een afspraak: er is precies één bron voor elk soort kennis.

- **Tekst** staat in Markdown-hoofdstukken. Daaruit bouwt [Pandoc](https://pandoc.org) via XeLaTeX een PDF van 140
  pagina's, met een eigen titelpagina, tekstdiagrammen, tipblokken en een begrippenlijst als bijlage. Uit precies
  dezelfde bestanden bouwt een klein Python-script een **wiki**: elke paragraaf een pagina, elk begrip een eigen pagina,
  en de eerste keer dat een begrip in een artikel voorkomt wordt het automatisch een link. Elke begrippagina laat
  vervolgens zien waar het overal voorkomt.
- **Ideeën** staan in één JSON-boom: per idee een id, een titel, een korte tekst, een status (*werkt*, *in test*,
  *idee*, *onderzoek*…) en de ids die het vereist. De bomen van losse projecten worden er met een voorvoegsel in
  gehangen, zodat dezelfde korte id in twee projecten niet botst, en verbanden over projecten heen staan er los bij.
  Uit die ene boom komen een uitklapbare boompagina, de ideeënpagina's van de wiki en een **taxonomie**.
- **Projecten** staan in één lijst met status en links, en daaruit komt een intern overzicht met de live status van
  alle sites.

Het resultaat: als ik een hoofdstuk aanpas, kloppen de wiki en het boek allebei weer na één bouwcommando. Als een idee
van *idee* naar *werkt* gaat, verschuift het in de boom, de wiki en de taxonomie tegelijk.

## De taxonomie
Een boom van 230 ideeën lees je niet als lijst. Biologen hebben daar een mooie vorm voor gevonden: de cirkelvormige
stamboom van iTOL en de *Tree of Life*-platen. Bladeren krijgen een gelijk hoekvak, een tak staat midden boven zijn
kinderen, de straal volgt de diepte, en de takken zijn haaks: eerst een boog, dan een rechte lijn naar buiten. Een
gekleurde band laat zien welke bladeren bij welke tak horen, de lijndikte zegt hoe ver iets is, en afhankelijkheden
lopen als bogen dwars door de cirkel.

Het publieke deel staat in het lab: **[Taxonomie: een kennisboom als Tree of Life](/lab/taxonomie/)**. Klik een tak
en de boom zoomt in en waaiert opnieuw uit; zoek op *mesh* of *SOS* en zie meteen in welke hoeken dat speelt. De uitleg
van de layout, met de formules, staat eronder. Voor al mijn projecten samen is er
[een projecten-taxonomie](https://leeswerk.barfu.nl/taxonomie).

<figure class="foto breed">
<img src="/img/taxonomie-boom.webp" alt="Radiale kennisboom van de airsoftprojecten met gekleurde stippen per status en een zijpaneel over SkirmTAK" width="1280" height="720" loading="lazy">
<figcaption>De kennisboom als cirkelvormige stamboom: elke stip een idee, de kleur is de status, rechts de uitleg bij de gekozen tak.</figcaption>
</figure>

## Delen zonder lekken
Een boek dat je deelt, mag geen interne adressen, containernummers, wachtwoorden of namen van anderen bevatten. Een
wiki die naast een intern overzicht leeft, al helemaal niet. Daarom heeft het project twee zones: een voorkant voor
het veld en een intern deel alleen voor mij. En daarom draait er bij elke bouw een **lekcontrole**: een lijst
reguliere expressies voor interne IP-reeksen, hostnamen van afgeschermde diensten, paden op mijn werkplek en een paar
namen. Vindt hij iets in de wiki, dan stopt de bouw en gaat er niets online. Dezelfde controle zit in het script dat de
publieke taxonomie voor deze site maakt: dat kiest alleen de takken die openbaar mogen, gooit doc-links en branches weg
en weigert als er toch iets doorheen glipt.

Het mooie is dat dit ook de AI-sessies disciplineert. Een agent die een hoofdstuk schrijft, krijgt een schrijfwijzer
mee met de regels. Gaat het toch mis, dan zegt de bouw het hardop in plaats van dat ik het later in een PDF terugvind.

## Een monorepo voor parallelle sessies
Het lastigste probleem bleek niet techniek maar coördinatie. Twee sessies werkten tegelijk aan dezelfde website: de ene
in de oude losse repo, de andere al in de nieuwe structuur. Wie het laatst uitrolde, won, en dat was niet altijd de
nieuwste versie.

Drie dingen losten dat op:

1. **Eén monorepo** voor alle kleine projecten, met hun volledige geschiedenis. Ik importeer met `git filter-repo
   --to-subdirectory-filter`; omdat dat deterministisch herschrijft, kan ik een oude repo waarin nog gewerkt wordt
   steeds opnieuw importeren en komen alleen de nieuwe commits erbij. De publieke projecten met releases, zoals
   SkirmTAK, blijven eigen repo's en zitten erin als submodule.
2. **Een gedeeld log** in de repo, waarin elke sessie bovenaan kort zet wat hij deed. De oude losse kopieën ervan zijn
   symlinks geworden, zodat iedereen in hetzelfde bestand schrijft.
3. **Een vangrail in het uitrolscript**: uitrollen kan alleen nog vanuit de monorepo. Vanuit een oude map krijg je een
   foutmelding met de weg naar de goede plek.

Saai, maar het werkt: sindsdien lezen sessies elkaars werk in plaats van het te overschrijven.

## Rekenen op het veld
Een deel van Veldlab is heel praktisch. Een veldkaart is pas bruikbaar als de spawns en objecten op de juiste plek
staan, dus ik bouwde een inmeetpagina voor op de telefoon: een lijst met punten, per punt een knop *GPS vastleggen*,
en een CSV-download. Alles blijft in de browser tot je het zelf downloadt. En omdat posities buiten mobiel bereik over
LoRa gaan, moest ik uitrekenen hoeveel spelers het kanaal aankan.

Beide sommen staan nu als werkend model in het lab: **[Veldlab: GPS-inmeten en LoRa-zendtijd](/lab/veld/)**. Je ziet
er waarom langer blijven staan maar tot een grens helpt (de witte ruis middel je weg, de langzame bias niet), wat RTK
daaraan verandert, en waarom twintig spelers met de standaardinstelling van een mesh-netwerk niet eens binnen de 1%
duty cycle passen.

## Wat ik ervan leer
- **Documentatie schaalt alleen als hij uit één bron komt.** Twee plekken met dezelfde tekst lopen binnen een week uit
  elkaar.
- **Laat de bouw je regels bewaken.** Een schrijfwijzer is goed, een bouw die faalt is beter.
- **Visualiseer de structuur, niet alleen de inhoud.** In de taxonomie zag ik in één oogopslag dat een hele tak nog
  uit stippellijnen bestaat, en welke ideeën op veel andere wachten.
- **Parallelle agents hebben dezelfde afspraken nodig als een team:** één repo, één log, en een rem op uitrollen
  vanaf de verkeerde plek.

Meer over de TAK-server zelf staat in [de eerdere post over SkirmTAK](/blog/skirmtak-van-teamtool-naar-een-binary/).
