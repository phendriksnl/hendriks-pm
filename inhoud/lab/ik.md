## Van hoeken naar positie, en terug
Een robotarm is een keten van segmenten met gewrichten ertussen. **Voorwaartse kinematica** is de makkelijke
kant op: je kent de hoeken en rekent uit waar de punt van de arm uitkomt. Tel per segment de hoeken tot dan toe
op ($\varphi_k = \sum_{j=1}^{k} \theta_j$) en loop de segmenten af:

$$p_n = p_0 + \sum_{k=1}^{n} L_k \begin{pmatrix}\cos\varphi_k \\ \sin\varphi_k\end{pmatrix}$$

**Inverse kinematica** (IK) is de vraag andersom: de punt moet *daar* komen, welke hoeken horen daarbij? Dat is
wat een robot, een animatiepersonage of een game-engine voortdurend doet. Het is lastiger: er zijn vaak oneindig
veel oplossingen, soms geen enkele (doel buiten bereik), en de vergelijkingen zijn niet-lineair.

## Twee segmenten: exact op te lossen
Met twee segmenten is het een driehoek, en dan helpt de cosinusregel. Voor een doel op $(x, y)$ vanaf de schouder:

$$\cos\theta_2 = \frac{x^2 + y^2 - L_1^2 - L_2^2}{2 L_1 L_2}$$

Dat geeft de ellebooghoek, met twee oplossingen: elleboog omhoog of omlaag. Met de schouderhoek erbij ben je
klaar. Vanaf drie segmenten zijn er meer onbekenden dan vergelijkingen. Dan kies je een iteratieve methode die
de arm stap voor stap naar het doel brengt. De twee bekendste zie je hierboven.

## CCD: Cyclic Coordinate Descent
CCD past telkens **één gewricht** aan, van het laatste naar de basis. Neem gewricht $p_i$, de punt $e$ en het
doel $t$, met de vectoren $a = e - p_i$ en $b = t - p_i$. Draai het gewricht over de hoek tussen die twee:

$$\Delta\theta_i = \mathrm{atan2}\!\left(a_x b_y - a_y b_x,\ a \cdot b\right)$$

Daarna ligt de punt op de lijn van het gewricht naar het doel. Alles voorbij het gewricht draait mee. Na een
hele ronde begin je weer bij het laatste gewricht, tot de punt dicht genoeg bij het doel is.

- **Sterk:** simpel, en het werkt met hoeken. Gewrichtslimieten (een servo die maar 180° kan) voeg je toe door
  $\Delta\theta_i$ af te kappen.
- **Zwak:** de gewrichten bij de punt doen het meeste werk, waardoor de arm zich vaak oprolt. Het heeft ook meer
  iteraties nodig. Zet het maximum op 1 en vergelijk met FABRIK.

## FABRIK: Forward And Backward Reaching Inverse Kinematics
FABRIK (Aristidou en Lasenby, 2011) werkt niet met hoeken, maar alleen met **punten en lengtes**. Eerst
controleer je of het doel bereikbaar is: als $\|t - p_0\| > \sum L_i$, strek je de arm gewoon recht naar het
doel. Anders doe je per iteratie twee halen.

1. **Achterwaarts:** zet de punt op het doel. Zet daarna elk volgend punt op de juiste afstand terug langs de
   lijn naar zijn buur:
   $$p_i' = p_{i+1}' + L_i \,\frac{p_i - p_{i+1}'}{\|p_i - p_{i+1}'\|}$$
2. **Voorwaarts:** de basis is nu verschoven, dus zet die terug op zijn vaste plek en doe hetzelfde de andere
   kant op.

- **Sterk:** convergeert snel, vaak in een paar iteraties, geeft natuurlijke houdingen en is goedkoop te rekenen:
  geen goniometrie, alleen wortels en delingen.
- **Zwak:** gewrichtslimieten zijn lastiger, omdat je na elke stap de punten moet terugzetten in een toegestane kegel.

## Zelf proberen
- **Stapmodus:** volg per deelstap wat er gebeurt. Bij CCD zie je het gewricht, de twee lijnen en de
  draaiboog. Bij FABRIK zie je welk punt verplaatst wordt en de cirkel met straal $L_i$ waarop het moet landen
  (rood achterwaarts, groen voorwaarts).
- **Maximaal 1 iteratie:** FABRIK zit na één ronde al vlak bij het doel. CCD heeft er meestal meer nodig.
- **Doel buiten de stippelcirkel:** FABRIK strekt de arm in één stap. CCD komt er ook, maar draait er langer omheen.
- **Meer segmenten:** het doel bereiken wordt makkelijker, maar de houding minder voorspelbaar. Dat is precies
  waarom echte robots extra regels krijgen, zoals limieten, een voorkeurshouding en het vermijden van botsingen.

Inverse kinematica gaf ik vooral in het vak robotica, waarin we ook met ROS 2 werkten en leerden omgaan met
lidar, mmWave-radar, point clouds en SLAM. Daarover gaat [Robotica: lidar, radar, point clouds en
SLAM](/lab/robotica/). Deze pagina laat zien hoe ik zo'n onderwerp uitleg: eerst het idee en de wiskunde, dan
zelf aan de arm trekken tot het klikt.
