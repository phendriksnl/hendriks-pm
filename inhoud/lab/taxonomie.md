Met tientallen projecten en honderden ideeën werkt een platte takenlijst niet meer. Je wilt zien waar het meeste werk
zit, wat al werkt en welke ideeën op elkaar wachten. Biologen hebben daar een beproefde vorm voor: de **cirkelvormige
stamboom**, zoals iTOL en de bekende *Tree of Life*-platen. Hieronder staat de publieke helft van mijn airsoft
kennis- en ideeënboom op die manier getekend: SkirmTAK, de hobby zelf en radio's en protocollen. Klik op een tak om in
te zoomen, op het midden om terug te gaan.

<!--TAX-->

## Wat je ziet
- **Elke tak** is een richting waarin een project kan groeien; de gekleurde band buitenom laat zien welke bladeren bij
  welke tak horen. Een klik op de band of op een knoop met kinderen zoomt in, en de boom waaiert opnieuw uit over de
  hele cirkel.
- **De lijn zegt hoe ver iets is:** dik is *werkt*, normaal is *in test* of *bezig*, gestippeld is *idee*, *onderzoek*
  of *geparkeerd*. Met *Kleur: status* zie je dat in één oogopslag.
- **Verbanden:** een idee kan een ander *vereisen*. Die afhankelijkheden lopen als bogen dwars door de cirkel, ook
  tussen takken. Kies een knoop en je ziet wat hij nodig heeft en wat hij mogelijk maakt.
- **Zoeken** dimt alles behalve de treffers en hun voorouders; Enter springt naar de eerste.

## Zo teken je een radiale boom
De layout is verrassend klein. Eerst krijgen de $n$ bladeren van de huidige wortel elk een gelijk hoekvak, met
bovenaan een open wig van $g$ radialen voor het overzicht:

$$\theta_i = \frac{g}{2} + \left(i + \tfrac{1}{2}\right)\frac{2\pi - g}{n}, \qquad i = 0, \dots, n-1$$

Een interne knoop komt midden boven zijn eerste en laatste kind te staan, $\theta = (\theta_{\text{eerste}} +
\theta_{\text{laatste}})/2$, en de straal volgt de diepte $d$ (tot de grootste diepte $D$):

$$r(d) = r_0 + (d - 1)\,\frac{R - r_0}{D - 1}$$

Met $\theta = 0$ bovenaan en met de klok mee wordt dat op het scherm $x = c_x + r \sin\theta$ en
$y = c_y - r \cos\theta$. Een tak is *orthogonaal*: eerst een boog op de straal van de ouder van $\theta_{\text{ouder}}$
naar $\theta_{\text{kind}}$, daarna een rechte lijn naar buiten. Dat houdt de boom leesbaar, ook met honderden
bladeren. Bladeren die minder diep liggen krijgen een gestippeld uitlijnlijntje naar de buitenring, zodat alle labels
netjes op één cirkel staan. Labels op de linkerhelft draaien 180° mee, anders lees je ze ondersteboven.

Inzoomen is niets anders dan dezelfde layout opnieuw uitrekenen met een andere wortel. Voor de animatie onthoudt elke
knoop zijn oude hoek en straal en schuift hij in een halve seconde naar de nieuwe; knopen die er nieuw bij komen,
groeien uit de plek van hun ouder. Wie `prefers-reduced-motion` aan heeft, krijgt geen animatie.

## Eén bron, meerdere weergaven
De data komt uit dezelfde JSON-boom waar ook de ideeënbomen van mijn projecten, een wiki en een boek uit worden
gebouwd: per idee een id, titel, korte tekst, status en de ids die het vereist. Een klein script kiest de takken die
openbaar mogen, haalt doc-links en branches weg en weigert te bouwen als er toch een intern adres of een naam van
iemand anders in staat. Zo kan ik de hele boom privé gebruiken en het publieke deel zonder zorgen hier laten zien.

- Wil je alle projecten zien in plaats van alleen airsoft: [de projecten-taxonomie](https://leeswerk.barfu.nl/taxonomie).
- De SkirmTAK-boom als uitklapbare lijst: [roadmap.skirmtak.com/tree](https://roadmap.skirmtak.com/tree/).
- Het verhaal erachter: [de blogpost over Veldlab](/blog/veldlab-een-bron-voor-wiki-boek-en-taxonomie/).
