+++
titel = "Jiskefet: ALICE Bookkeeping-systeem voor CERN"
kort = "Run-bookkeeping en metadata voor het ALICE-experiment, ontworpen om tot het einde van LHC Run 4 (2029) mee te gaan."
status = "Afgerond (HvA, 2018–2022)"
rol = "Projectcoördinator (HvA) & co-auteur wetenschappelijke publicatie"
url = "https://doi.org/10.1051/epjconf/202024504023"
afbeelding = "jiskefet-kaart.webp"
alt = "Patrick met een ALICE-helm in de ondergrondse hal van het ALICE-experiment bij CERN"
stack = ["TypeScript", "Node.js", "NestJS", "Mithril", "MariaDB", "Nginx", "PM2", "Ansible", "REST / OpenAPI", "IEEE 830"]
domeinen = ["architectuur", "onderwijs"]
scene = "netwerk"
+++
Een nieuw run-bookkeeping- en metadatasysteem voor het ALICE-experiment bij CERN, ontwikkeld tijdens LHC
Long Shutdown 2. Het vervangt het oude ALICE Electronic Logbook en AliMonitor en is ontworpen voor productie tot
het einde van LHC Run 4 in 2029.

Ik coördineerde het project namens de Hogeschool van Amsterdam: requirements-analyse volgens IEEE Std 830,
systeemarchitectuur (OpenAPI/REST, datamodel, deployment-inrichting) en de aansturing van opeenvolgende
internationale studententeams uit Amsterdam en van de Moscow Polytechnic University.

<figure class="foto">
<img src="/img/cern-alice.webp" alt="Selfie met een groene ALICE-helm voor de ALICE-detector in de ondergrondse hal bij CERN" width="640" height="640" loading="lazy">
<figcaption>Bij het ALICE-experiment op CERN, in de ondergrondse hal met de detector op de achtergrond.</figcaption>
</figure>

## Samenwerking met Moskou
De studententeams kwamen niet alleen uit Amsterdam. Ook de Moscow Polytechnic University werkte mee aan
Jiskefet. Voor die samenwerking reisde ik voor mijn werk naar Moskou. Zo'n project met teams in twee landen en twee onderwijssystemen vraagt om
heldere requirements, een gedeelde architectuur en afspraken die zonder uitleg overdraagbaar zijn naar het
volgende team.

<figure class="foto">
<img src="/img/moskou.webp" alt="Patrick op het Rode Plein in Moskou, met de Basiliuskathedraal op de achtergrond" width="620" height="1000" loading="lazy">
<figcaption>Op het Rode Plein in Moskou, tijdens de reis voor de samenwerking met de Moscow Polytechnic University.</figcaption>
</figure>

## Architectuurinzichten
- **Synchroon tegenover asynchroon.** Data-acquisitie gebeurt synchroon (runs binnen een LHC-fill); verwerking
  asynchroon (reconstruction passes op de $O^2$-farm en het Grid). Het datamodel houdt die twee werelden bewust
  uit elkaar.
- **Duurzaamheid over tien jaar.** Wetenschappelijke software die 10+ jaar meegaat met steeds wisselende
  ontwikkelteams vraagt om intrinsieke duurzaamheid (leesbare code, tests, documentatie) en extrinsieke
  duurzaamheid (afhankelijkheden, hosting, overdracht).
- **Afhankelijkheden.** Dependency-management in het Node.js-ecosysteem, afgestemd op CERN's eigen
  WebUI-ontwikkelingen.

Het werk is gepubliceerd op CHEP 2019; zie [publicaties](/publicaties/).
