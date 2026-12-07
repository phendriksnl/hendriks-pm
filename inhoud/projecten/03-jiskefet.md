+++
titel = "Jiskefet: ALICE Bookkeeping-systeem voor CERN"
kort = "Run-bookkeeping en metadata voor het ALICE-experiment, ontworpen om tot het einde van LHC Run 4 (2029) mee te gaan."
status = "Afgerond (HvA, 2018–2022)"
rol = "Projectcoördinator (HvA) & co-auteur wetenschappelijke publicatie"
url = "https://doi.org/10.1051/epjconf/202024504023"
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
