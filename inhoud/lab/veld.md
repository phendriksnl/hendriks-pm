Twee rekensommen die ik steeds opnieuw maakte toen ik airsoftvelden in kaart bracht voor
[SkirmTAK](/projecten/skirmtak/): hoe nauwkeurig is een GPS-meting met je telefoon, en hoeveel kun je eigenlijk over
LoRa versturen als twintig spelers tegelijk hun positie delen? Allebei hier als werkend model.

## 1. Een veld inmeten met GPS
Een veldkaart is pas bruikbaar als de spawns, de safe zone en de objecten op de juiste plek staan. De goedkoopste
manier is erheen lopen en met je telefoon meten. Maar één meting kan er meters naast zitten. Helpt het om langer te
blijven staan?

<!--GPS-->

Een GPS-positie is grofweg de waarheid plus twee soorten fout. De **witte ruis** verschilt per seconde en is
onafhankelijk; die middel je weg. De **bias** verloopt langzaam: atmosfeer, weerkaatsing tegen bomen en containers,
de stand van de satellieten. Die blijft minutenlang dezelfde kant op wijzen. In het model is dat een Gauss-Markov-proces
met correlatietijd $\tau$:

$$b_{t+1} = a\,b_t + \sigma_b\sqrt{1 - a^2}\;w_t, \qquad a = e^{-\Delta t/\tau}$$

Als alle ruis wit was, zou de fout van het gemiddelde dalen als $\sigma/\sqrt{N}$: vier keer zo lang meten is twee keer
zo nauwkeurig. De oranje lijn in de grafiek laat zien dat het in werkelijkheid na een minuut afvlakt: de bias middel
je niet weg door te blijven staan, wel door op een ander moment terug te komen. Pas **RTK** (een basisstation in de buurt
dat correcties stuurt) haalt beide weg en brengt je naar centimeters.

De praktische les die ik eruit trok: per punt zo'n dertig seconden meten, alles met een tijdstip opslaan, en de
belangrijkste punten op een tweede dag nog eens meten. Daarvoor bouwde ik een inmeetpagina die op de telefoon werkt:
een lijst met punten, een knop *GPS vastleggen* per punt, en een CSV-download. Er gaat niets naar een server; de
metingen blijven in de browser tot je ze zelf downloadt.

## 2. LoRa: zendtijd en duty cycle
Waar geen mobiel bereik is, gaan posities over LoRa: lage snelheid, grote afstand, weinig stroom. In de EU mag je op
868 MHz maar een klein deel van de tijd zenden, de **duty cycle**: meestal 1%, in één subband 10%. De zendtijd van een
bericht volgt uit de spreading factor $SF$, de bandbreedte $BW$ en de coding rate:

$$T_{\text{sym}} = \frac{2^{SF}}{BW}, \qquad
N_{\text{payload}} = 8 + \max\!\left(\left\lceil \frac{8\,PL - 4\,SF + 28 + 16}{4\,(SF - 2\,DE)} \right\rceil (CR + 4),\ 0\right)$$

$$T_{\text{lucht}} = (n_{\text{preambule}} + 4{,}25)\,T_{\text{sym}} + N_{\text{payload}}\,T_{\text{sym}}$$

Hierin is $PL$ de lengte van het bericht in bytes en $DE = 1$ als een symbool langer duurt dan 16 ms (*low data rate
optimize*). Elke stap in $SF$ verdubbelt de zendtijd en geeft een paar dB extra bereik.

<!--LORA-->

Het tweede deel van de som is het kanaal. LoRa-meshes zenden zonder afspraak wanneer ze willen; overlappen twee
berichten, dan gaan ze meestal allebei verloren. Dat is **pure ALOHA**: bij een kanaalbelasting $G$ (de som van alle
zendtijd gedeeld door de tijd) komt een bericht met kans $e^{-2G}$ heel aan. Met de standaardinstelling van Meshtastic
kost één positie al ruim een halve seconde lucht; twintig spelers die elke tien seconden zenden, mogen dat niet eens
binnen 1% duty cycle, en het kanaal zou zo vol zitten dat bijna negen van de tien berichten botsen.

Daarom staan er in mijn plannen drie dingen: posities in **12 bytes** in plaats van een tekstbericht, een snellere
instelling (een lagere $SF$) met wat minder bereik op een veld van een paar honderd meter, en alleen zenden als een
speler echt verplaatst is. Probeer het zelf: zet de preset op *ShortFast*, het bericht op 28 bytes, en kijk hoe de
rode blokjes grotendeels verdwijnen.
