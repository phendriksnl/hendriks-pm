+++
titel = "mySmartLock: slim sleutelbeheer met IoT"
kort = "Afstudeeronderzoek en werkend prototype: een elektronische sleutelbuis voor bewakingsdiensten, te openen met de smartphone, met meldingen over LoRa."
status = "Afgerond (afstuderen, 2018)"
afbeelding = "mysmartlock-kaart.webp"
alt = "Het mySmartLock-prototype: Blue Gecko-ontwikkelbord, servo, LoRa-ontwikkelkit en een gaatjesbord met de sensoren"
rol = "Afstudeerder R&D (onderzoek, hardware-prototype en firmware), Alphatronics B.V. in Nijkerk"
stack = ["Embedded C", "Silicon Labs Blue Gecko (BGM111)", "Bluetooth Low Energy", "LoRaWAN", "Murata CMWX1ZZABZ (STM32L + SX1276)", "The Things Network", "I²C / UART / PWM"]
domeinen = ["embedded"]
scene = "waterval"
+++
Bewakingsdiensten rijden 's nachts langs tientallen panden. Bij elk pand hangt een sleutelbuis met de sleutel van
dat gebouw. De bewaker sjouwt dus een enorme sleutelbos mee. Dezelfde cilinder voor meerdere panden gebruiken lost
dat niet op: één verloren of nagemaakte sleutel brengt dan meteen al die panden in gevaar. Bewakingsdiensten
vroegen Alphatronics om een oplossing. Het idee werd **mySmartLock**: een elektronische sleutelbuis die je met je
smartphone opent, die alarm slaat bij sabotage en die weet of de sleutel er nog in zit.

Mijn afstudeeropdracht was het elektronische deel: uitzoeken hoe je dit veilig en energiezuinig bouwt, en het
met een werkend prototype laten zien.

<figure class="foto breed">
<img src="/img/mysmartlock.webp" alt="Het prototype op tafel: bovenaan het Silicon Labs Blue Gecko-ontwikkelbord met een servo, onderaan een ST LoRa-ontwikkelkit met antenne en een gaatjesbord met de accelerometer en de sleutelsensor" width="1000" height="751" loading="lazy">
<figcaption>Het prototype: Blue Gecko-bord met servo (boven), LoRa-kit met antenne en het gaatjesbord met de sensoren (onder). De onderdelen zitten op headers, zodat ik het stroomverbruik per onderdeel kon meten.</figcaption>
</figure>

## Eisen
- Bij sabotage of inbraak een melding over internet sturen, zonder afhankelijk te zijn van wifi of een lokaal
  netwerk.
- Werken met zoveel mogelijk smartphones.
- De elektronica past in 50 × 25 mm, want zoveel ruimte is er in de buis.
- Minimaal een jaar op één batterij (een CR123A van 3 V en 1550 mAh).

## Onderzoek en keuzes
De hoofdvraag was: *wat is de beste methode om een veilige en energiezuinige elektronische sleutelbuis te
realiseren?* Die heb ik in vijf deelvragen opgesplitst.

- **Naar internet: LoRa.** Ik vergeleek de drie LPWAN-technieken met een Nederlandse aanbieder: LoRa (KPN),
  Sigfox (Aerea) en NB-IoT (T-Mobile). Technisch kwam NB-IoT als beste uit de bus: het grootste bereik en
  wereldwijd te gebruiken. Alphatronics koos toch voor LoRa. Het is goedkoper, ze hadden er al ervaring mee, en
  modules met de Semtech SX1276 kunnen ook op Sigfox. Zo hoefden ze nog niet te gokken welk IoT-netwerk zou
  winnen. Van de modules met Sigfox-ondersteuning werd het de **Murata CMWX1ZZABZ** (STM32L-microcontroller met
  LoRa-radio): even goed als het alternatief, maar bijna € 7 per stuk goedkoper.
- **Naar de smartphone: Bluetooth Low Energy.** Wifi is te onzuinig. NFC heeft lang niet elke telefoon, en de
  antenne kan niet achter de metalen voorkant van de buis. Van zes BLE-modules koos ik de **Silicon Labs Blue
  Gecko BGM111**. Hij is niet de goedkoopste, maar heeft de beste documentatie en tools, en het ontwikkelbord heeft
  een ingebouwde energieprofiler om het stroomverbruik te meten.
- **Sabotage: een accelerometer** (ST LIS2DH). Daarop stel je zelf een filter en een drempelwaarde in, en hij geeft
  een interrupt. Daardoor ziet hij boren of hameren, maar geeft hij weinig valse meldingen. Passieve sensoren
  melden elk tikje.
- **Sleutel aanwezig: een capacitieve sensor** (Azoteq IQS620). De sensor kan zowel inductief als capacitief meten,
  en ik heb beide getest. Capacitief won: één antenne in plaats van twee gekalibreerde spoelen, minder stroom, en
  hij ziet ook niet-metalen pasjes of tags.

## Ontwerp
De BLE-microcontroller is het hart van het systeem. Hij slaapt bijna altijd, wordt periodiek wakker om zich via
Bluetooth te melden, en reageert verder op gebeurtenissen (event-driven). De accelerometer en de sleutelsensor
hangen aan I²C en wekken hem met een interrupt. De LoRa-module hangt aan UART, en een servo (PWM) ontgrendelt
het mechanisme. Meldingen gingen via **The Things Network** naar een eigen democonsole, en een demo-app opende de
buis via Bluetooth. Bij de presentatie liet ik live zien hoe meldingen doorkwamen, hoe sabotage en de sleutel
gedetecteerd werden en hoe de buis openging. De demopagina stond toen ook al op hendriks.pm.

## Stroomverbruik: specificatie tegenover meting
Dit was het lastigste en meest leerzame deel.

| Onderdeel | Idle volgens datasheet | Idle gemeten op het prototype |
|---|---|---|
| Bluetooth-microcontroller | 3 µA | 46 µA |
| Sleutelsensor | 1 µA | 30 µA |
| Sabotagesensor | 6 µA | 78 µA |
| LoRa-module | 1 µA | 26 000 µA |

Het prototype als geheel gebruikte **26,75 mA**. Daarmee is een CR123A in ruim twee dagen leeg. Bijna al dat
verbruik kwam van het LoRa-*ontwikkelbord*, met zijn programmeer- en debugelektronica, en niet van de module
zelf. Door elk onderdeel apart te meten (eerst een nulmeting met alleen de microcontroller, dan per component)
werd dat zichtbaar. Zonder de overhead van de ontwikkelborden kwam ik in de presentatie uit op een realistisch
verbruik van zo'n **40 µA**, goed voor **ruim vier jaar** op één batterij. Dat is ruim boven de eis van één jaar.

## Conclusie en aanbevelingen
Het concept werkt: LoRa met landelijke dekking, Bluetooth naar de smartphone, betrouwbare sabotagedetectie met een
accelerometer en sleuteldetectie met een capacitieve sensor. Voor een product adviseerde ik:
- een eigen printplaat zonder ontwikkelborden, en de voeding van de sleutelsensor en de servo met MOSFET's
  helemaal uitschakelen als ze niet nodig zijn;
- onderzoeken of de capacitieve sensor die al in de BGM111 zit de losse IQS620 kan vervangen. Dat scheelt
  onderdelen, kosten en stroom;
- vervolgonderzoek naar de beveiliging van de draadloze verbinding. In dit onderzoek ging het om de fysieke
  beveiliging met sensoren, en voor een product waarmee je een sleutel vrijgeeft is de draadloze beveiliging
  minstens zo belangrijk.

Afstudeeropdracht voor de bachelor Technische Informatica aan de Hogeschool van Amsterdam, uitgevoerd bij de
R&D-afdeling van Alphatronics (onderdeel van TKH Group) in Nijkerk. Begeleider: dr. M. Teitsma.
