Een mobiele robot moet drie vragen beantwoorden: *wat zie ik*, *waar ben ik* en *hoe kom ik daar*. In het
robotica-vak dat ik gaf, liepen we die vragen langs met sensoren als lidar en mmWave-radar en met het software-ecosysteem dat de
robotwereld daarvoor gebruikt: ROS 2. Deze pagina volgt dezelfde lijn, met drie werkende visualisaties.

## ROS 2 in vogelvlucht
ROS 2 (Robot Operating System) is geen besturingssysteem, maar een middleware met een grote verzameling
bibliotheken. Een robot bestaat er uit losse **nodes**: kleine programma's die elk één ding doen, zoals de lidar
uitlezen, de wielen aansturen of een kaart bouwen. Ze praten met elkaar via **topics**: benoemde kanalen waarop
een node berichten publiceert en waarop andere nodes zich abonneren. Onder de motorkap regelt DDS dat transport,
ook tussen computers.

<figure class="schema">
<svg viewBox="0 0 720 250" role="img" aria-label="ROS 2-graaf: de lidar-driver publiceert /scan, de wielodometrie publiceert /odom en de transformatie odom naar base_link; slam_toolbox gebruikt beide en publiceert /map en de transformatie map naar odom; Nav2 en RViz2 gebruiken de kaart">
<defs><marker id="ros-pijl" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L8 4L0 8z" fill="#4fd6c8"/></marker></defs>
<g font-family="ui-monospace,monospace" font-size="12" fill="#d9e0e8">
<g fill="rgba(79,214,200,.06)" stroke="#4fd6c8">
<rect x="10" y="20" width="150" height="44" rx="22"/><rect x="10" y="150" width="150" height="44" rx="22"/>
<rect x="290" y="85" width="150" height="44" rx="22"/><rect x="560" y="30" width="150" height="44" rx="22"/><rect x="560" y="140" width="150" height="44" rx="22"/>
</g>
<text x="85" y="46" text-anchor="middle">lidar-driver</text><text x="85" y="176" text-anchor="middle">wielodometrie</text>
<text x="365" y="111" text-anchor="middle">slam_toolbox</text><text x="635" y="56" text-anchor="middle">Nav2</text><text x="635" y="166" text-anchor="middle">RViz2</text>
<g stroke="#4fd6c8" fill="none" marker-end="url(#ros-pijl)">
<path d="M160 42C220 42 240 95 286 100"/><path d="M160 172C220 172 240 120 286 116"/>
<path d="M440 100C500 90 510 56 556 52"/><path d="M440 114C500 124 510 160 556 162"/>
</g>
<g fill="#ffb547" font-size="11"><text x="190" y="58">/scan</text><text x="182" y="158">/odom + tf</text><text x="470" y="78">/map</text><text x="470" y="146">/map, tf</text></g>
<text x="10" y="232" fill="#93a1b0" font-size="11">tf-boom: map → odom → base_link → laser · slam_toolbox corrigeert map → odom, de wielen leveren odom → base_link</text>
</g></svg>
<figcaption>Een typische ROS 2-opstelling voor kaarten maken. Rondjes zijn nodes, pijlen zijn topics.</figcaption>
</figure>

Een paar begrippen die steeds terugkomen:
- **Berichttypes** liggen vast: een lidar publiceert `sensor_msgs/LaserScan` (een rij afstanden met een begin- en
  staphoek), een 3D-sensor `sensor_msgs/PointCloud2`, een kaart is een `nav_msgs/OccupancyGrid`. Daardoor kun je
  nodes van verschillende makers aan elkaar knopen.
- **tf2** houdt bij hoe alle assenstelsels ten opzichte van elkaar staan: de wereld (`map`), het startpunt
  van de wielodometrie (`odom`), de robot (`base_link`) en elke sensor. Zo kan elke node een meting omrekenen naar
  het stelsel dat hij nodig heeft.
- **Gereedschap:** RViz2 om alles live te bekijken, `ros2 bag` om sensordata op te nemen en later af te spelen,
  en launch-bestanden om een hele robot met één commando te starten.

## Lidar: afstand meten met licht
Een lidar stuurt een laserpuls uit en meet hoe lang die erover doet om terug te komen. Afstand is dan
$r = \frac{c \cdot t}{2}$, want het licht gaat heen en terug. Een draaiende 2D-lidar doet dat honderden keren
per omwenteling. Het resultaat is een ring van punten op één hoogte. Een 3D-lidar heeft meerdere lasers boven
elkaar en geeft een complete point cloud (zie verderop).

## SLAM: een kaart maken terwijl je niet weet waar je bent
SLAM staat voor *Simultaneous Localization and Mapping*. Het is een kip-en-eiprobleem: om een kaart te maken
moet je weten waar je bent, en om te weten waar je bent heb je een kaart nodig.

De eerste gok komt van de **wielodometrie**: tel hoe vaak de wielen draaien en reken uit hoe ver je gereden
bent. Elke kleine fout (een slippend wiel, een iets te kleine wieldiameter) telt op, en na een rondje staat de
robot in zijn eigen hoofd ergens anders. Daarom vergelijkt SLAM elke nieuwe lidar-scan met wat hij al kent:
**scan matching**. Een klassieke methode is **ICP** (Iterative Closest Point):
1. Leg de nieuwe scan op de plek waar de odometrie denkt dat de robot staat.
2. Zoek voor elk scanpunt $q_i$ het dichtstbijzijnde kaartpunt $m_i$.
3. Bereken de draaiing $R$ en verschuiving $t$ die de som $\sum_i \| R\,q_i + t - m_i \|^2$ zo klein mogelijk maken.
   In 2D kan dat exact. Met de zwaartepunten $\bar q$ en $\bar m$, en $q' = q - \bar q$ en $m' = m - \bar m$,
   is de hoek
   $$\theta = \mathrm{atan2}\left(\sum (q'_x m'_y - q'_y m'_x),\ \sum (q'_x m'_x + q'_y m'_y)\right)$$
4. Herhaal tot er niets meer verandert.

De kaart zelf is een **occupancy grid**: een raster waarin elke cel bijhoudt hoe waarschijnlijk hij bezet is. Elke
straal maakt de cellen onderweg wat waarschijnlijker *vrij* en de cel waar hij eindigt wat waarschijnlijker
*bezet*. Dat bijhouden gebeurt in log-odds, omdat je dan gewoon kunt optellen:
$l_t = l_{t-1} + \log\frac{p}{1-p}$.

<!--LIDAR-->

Probeer dit:
- **Zet scan matching uit:** de oranje route loopt steeds verder weg van de werkelijke (gestippeld), en de kaart
  wordt een vlek van dubbele muren.
- **Zet scan matching aan en de odometriefout hoog:** de kaart blijft scherp, ook als de robot na een rondje
  terugkomt in de eerste kamer.
- **Meer lidarruis:** muren worden dikker, maar omdat ICP over honderden punten middelt, blijft de positie goed.

In het echt zit er nog een laag boven. Scan matching (de *front-end*) houdt de fout klein, maar heft hem niet op.
Een *back-end* bewaart de route als een graaf van posities met de metingen ertussen. Herkent de robot een plek
waar hij eerder was (**loop closure**), dan komt er een extra verbinding in die graaf, en een optimalisatie trekt
de hele route en kaart weer recht. In ROS 2 doen pakketten als `slam_toolbox` en Cartographer dit. Is de kaart
eenmaal klaar, dan lokaliseert de robot zich daarop met een particle filter (AMCL), en plant Nav2 de route.

## mmWave-radar: afstand én snelheid in één meting
Een mmWave-radar (rond 60 of 77 GHz) werkt anders dan een lidar. Hij zendt een **chirp** uit: een signaal waarvan
de frequentie in korte tijd lineair oploopt, met helling $S = B / T_r$. De echo van een voorwerp op afstand $R$
komt $\tau = 2R/c$ later terug. Meng je de echo met wat je op dat moment uitzendt, dan houd je een toon over
met de **beatfrequentie**

$$f_b = S\,\tau = \frac{2 S R}{c}$$

Afstand wordt zo een frequentie, en een FFT over de samples van één chirp geeft een afstandsprofiel. Twee doelen
zijn te scheiden als ze minstens $\Delta R = \frac{c}{2B}$ uit elkaar liggen. Meer bandbreedte geeft dus een
scherper beeld.

Snelheid komt uit de **fase**. Beweegt een doel tussen twee chirps een fractie van een golflengte, dan verschuift
de fase van zijn toon met $\Delta\varphi = \frac{4\pi v T_c}{\lambda}$. Een tweede FFT over een reeks chirps zet
dat om in snelheid. Samen geeft dat een **range-Doppler-kaart**. Met meerdere ontvangstantennes geeft het
faseverschil daartussen ook de richting.

<!--RADAR-->

Probeer dit:
- **Zet doel B aan en leg het 10 cm achter doel A:** bij 0,5 GHz zie je één vlek, bij 4 GHz twee.
- **Zet de bandbreedte op 4 GHz en schuif een doel voorbij het maximale bereik:** het duikt op een verkeerde
  afstand weer op.
- **Geef de doelen een verschillende snelheid:** op dezelfde afstand zijn ze dan toch te scheiden, en dat kan een
  lidar niet.

Ten opzichte van lidar ziet radar door rook, mist, regen en stof, en meet hij snelheid direct. Daar staat
tegenover dat het beeld veel grover is: een radar-point cloud bestaat uit tientallen tot honderden punten per
meting, niet uit tienduizenden. Ook geven reflecties via muren en vloer schijndoelen. In de praktijk combineer
je beide sensoren (*sensor fusion*).

## Point clouds: van punten naar objecten
Een 3D-lidar levert per omwenteling tienduizenden punten met een $x$, $y$ en $z$. In ROS 2 heet dat een
`PointCloud2`. Om er iets mee te kunnen, volgt bijna elke toepassing dezelfde stappen, zoals in de Point Cloud
Library (PCL):
1. **Voxel-filter:** verdeel de ruimte in kubusjes (bijvoorbeeld van 10 cm) en houd per kubus één gemiddeld punt
   over. Dichtbij liggen de punten veel dichter op elkaar dan veraf; dit maakt dat gelijkmatiger en scheelt veel
   rekenwerk.
2. **Grondvlak verwijderen met RANSAC:** kies willekeurig drie punten, maak er een vlak van en tel hoeveel
   punten binnen een paar centimeter van dat vlak liggen. Herhaal dat vaak, houd het beste vlak en haal die
   punten weg. Met de eis dat het vlak ongeveer horizontaal ligt, kiest hij de vloer en niet een muur.
3. **Clusteren:** punten die dicht bij elkaar liggen, horen bij hetzelfde object (*euclidisch clusteren*).
   Elke groep krijgt een kader. Dat is de basis voor objectdetectie en voor botsingen ontwijken.

<!--WOLK-->

Draai de wolk met je muis of vinger, of met de pijltjestoetsen. Let op de ringen op de vloer: dat zijn de
afzonderlijke lasers, en hoe verder weg, hoe verder ze uit elkaar liggen. Achter elk object zit een
**schaduw** zonder punten: daar kan de sensor niet kijken. Vandaar dat robots en auto's meerdere sensoren
hebben.

Inverse kinematica hoorde ook bij dit vak, voor robotarmen in plaats van rijdende robots: zie
[Inverse kinematica: CCD en FABRIK](/lab/ik/).
