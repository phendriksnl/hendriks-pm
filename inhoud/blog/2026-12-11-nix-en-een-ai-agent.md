+++
titel = "Een AI-agent laten bouwen en uitrollen: waarom alles via Nix loopt"
datum = "2026-12-11"
samenvatting = "Ik laat een AI-agent (Claude Code) diensten bouwen en uitrollen op mijn Proxmox-cluster. Dat werkt omdat alles in een Nix-flake staat: één regel configuratie, één commando, en elke stap is na te lezen in git."
afbeelding = "proxmox-installatie.webp"
alt = "Een Proxmox VE-installatie op een mini-pc: het scherm met de schijfkeuze voor ZFS"
tags = ["Nix", "NixOS", "Proxmox", "AI", "Infrastructure as Code"]
scene = "raster"
+++
Veel van mijn homelab-werk doe ik tegenwoordig samen met een AI-agent: Claude Code, in een terminal op een
werkplekcontainer. Ik zeg wat ik wil hebben. De agent schrijft de code, bouwt het en zet het live, ook deze
website. Dat gaat alleen goed als de agent niet hoeft te improviseren op een server. Daarom staat alles wat er
draait in een Nix-flake, en loopt elke uitrol via dezelfde route.

## Het probleem met "log even in en installeer het"
Een agent die via SSH pakketten installeert en configbestanden aanpast, werkt prima, tot je wilt weten wát hij
gedaan heeft. Na een paar weken heb je containers die niemand meer kan nabouwen. Wat er veranderd is staat
alleen nog in een chatgeschiedenis. Voor mij moet het omgekeerd: de repo is de waarheid, en een server is
daar alleen een afdruk van.

## De route: één regel, één commando
Elke dienst is een NixOS-container (een unprivileged Proxmox-LXC). Alles wat de container is, staat in de flake:
- `hosts.nix`: per dienst het containernummer, de node, het adres, de poorten, cpu/geheugen/schijf, en of de site
  openbaar is of achter de login staat;
- `services/<dienst>.nix`: een gewone NixOS-module per dienst. Voor een statische site als deze is dat Caddy dat
  één map serveert;
- eigen software zit in een eigen repo met een eigen flake, die als input aan de homelab-flake hangt.

Een nieuwe dienst toevoegen is dan één regel:

```nix
portfolio = locatie // {
  vmid = …; node = "…"; ip = "…";
  service = "web"; ports = [ 80 ]; publiek = true;
  cores = 1; memory = 256; disk = 2;
};
```

en één commando: `dienst.sh maak portfolio`. Dat script doet de rest:

<figure class="schema">
<svg viewBox="0 0 720 150" role="img" aria-label="Stappen van dienst.sh maak: regel in hosts.nix, nix build van het containersjabloon, pct create op de Proxmox-node, DNS-record en Caddy-site, en daarna https met een certificaat">
<defs><marker id="nx-pijl" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L8 4L0 8z" fill="#4fd6c8"/></marker></defs>
<g font-family="ui-monospace,monospace" font-size="12" fill="#d9e0e8">
<rect x="10" y="30" width="124" height="70" rx="6" fill="rgba(255,181,71,.08)" stroke="#ffb547"/>
<text x="22" y="54">hosts.nix</text><text x="22" y="72" fill="#93a1b0">één regel</text><text x="22" y="88" fill="#93a1b0">in git</text>
<rect x="152" y="30" width="124" height="70" rx="6" fill="rgba(79,214,200,.06)" stroke="#4fd6c8"/>
<text x="164" y="54">nix build</text><text x="164" y="72" fill="#93a1b0">LXC-sjabloon</text><text x="164" y="88" fill="#93a1b0">uit de flake</text>
<rect x="294" y="30" width="124" height="70" rx="6" fill="rgba(79,214,200,.06)" stroke="#4fd6c8"/>
<text x="306" y="54">pct create</text><text x="306" y="72" fill="#93a1b0">op de node</text><text x="306" y="88" fill="#93a1b0">en starten</text>
<rect x="436" y="30" width="124" height="70" rx="6" fill="rgba(79,214,200,.06)" stroke="#4fd6c8"/>
<text x="448" y="54">DNS + Caddy</text><text x="448" y="72" fill="#93a1b0">record en site</text><text x="448" y="88" fill="#93a1b0">uitgerold</text>
<rect x="578" y="30" width="132" height="70" rx="6" fill="rgba(255,181,71,.08)" stroke="#ffb547"/>
<text x="590" y="54">https://…</text><text x="590" y="72" fill="#93a1b0">certificaat</text><text x="590" y="88" fill="#93a1b0">± 2 minuten</text>
<path d="M134 65H148" stroke="#4fd6c8" marker-end="url(#nx-pijl)"/><path d="M276 65H290" stroke="#4fd6c8" marker-end="url(#nx-pijl)"/>
<path d="M418 65H432" stroke="#4fd6c8" marker-end="url(#nx-pijl)"/><path d="M560 65H574" stroke="#4fd6c8" marker-end="url(#nx-pijl)"/>
<text x="10" y="132" fill="#93a1b0" font-size="11">bijwerken: nix build → nix copy → switch-to-configuration · de data in de container blijft staan</text>
</g></svg>
<figcaption>Wat er gebeurt bij <code>dienst.sh maak</code>. Daarna hoeft de agent alleen de wijziging te committen.</figcaption>
</figure>

Bijwerken gaat net zo voorspelbaar. Het systeem wordt lokaal gebouwd en met `nix copy` naar de container gestuurd,
en daarna wordt de nieuwe generatie geactiveerd. Er wordt niets op de server zelf gecompileerd of met de hand
aangepast. De vorige generatie blijft staan om naar terug te gaan.

## Waarom dit zo goed werkt met een agent
- **De agent werkt in tekst, en Nix ook.** Een dienst is een functie van een paar bestanden. De agent leest wat
  er is, past het aan en laat `nix flake check` alles evalueren voordat er iets live gaat. Een typfout strandt op
  mijn werkplek, niet op een server.
- **Elke wijziging is een diff.** Ik review geen terminalsessie, maar een commit. Wat de agent gedaan heeft, kan ik
  achteraf teruglezen, en een ander mens ook.
- **Herhaalbaar is ook herstelbaar.** Omdat een container volledig uit de flake komt, kan ik hem weggooien en
  opnieuw maken. Alleen de data en de geheimen gaan niet mee; die staan in de back-ups.
- **Eén vaste route.** De agent hoeft niet per dienst uit te zoeken hoe DNS, de reverse proxy en het certificaat
  geregeld moeten worden. Dat zit in het script, en dat script is getest.

## Proxmox: SSH voor bouwen, een API-token om te kijken
De agent maakt containers via het script: `pct create` op de juiste node, over SSH. Zo komt elke container uit de
flake en staat hij in `hosts.nix`. Daarnaast is er een Proxmox-API-token. Dat gebruikt Home Assistant voor de
status van de nodes, en de agent gebruikt het via een MCP-server om het cluster te bekijken: welke gasten er
draaien, hoe vol een node is, welk IP een container heeft.

Hoe het token is geregeld:
- Het geheim staat in een bestand met rechten `0600` op de werkplek. Een klein startscript leest het in bij het
  starten van de MCP-server. In de configuratie van de agent zelf staat het niet, en in git ook niet.
- Commando's uitvoeren ín gasten staat in die MCP-server helemaal uit.
- Inloggen in de webinterface gaat apart, via single sign-on met Kanidm.

## Grenzen die ik bewust trek
- **Geheimen nooit in git of in de chat.** Wachtwoorden en tokens staan in bestanden op de machine die ze nodig
  heeft. In de repo staat alleen wáár ze staan.
- **Onomkeerbare stappen vragen bevestiging.** `dienst.sh weg` wil de naam van de dienst getypt zien. Een merge,
  een push of een deploy naar productie doet de agent pas als ik dat zeg.
- **Sommige dingen doe ik zelf.** Beheerwachtwoorden kopiëren of clusterrechten uitdelen laat de agent bij mij
  liggen, en dat vind ik terecht.

Eén fout heeft dat aangescherpt. Het uploadscript zoekt paden op vanuit zijn eigen repo, en bij de eerste uitrol
van deze site kreeg het een relatief pad mee. Daardoor zette het een paar minuten de verkeerde map online. Het
is binnen een paar minuten hersteld. Sindsdien heeft deze site een eigen `rol-uit.sh` die altijd een absoluut
pad meegeeft, en staat de valkuil in de documentatie van het script. Ook dat is een voordeel van alles in git:
de fix is één commit, en de volgende sessie leest hem gewoon terug.

## Wat het oplevert
Een idee als "zet hier even een testsite voor neer" kost me nu een zin en een paar minuten wachten. Wat er
daarna draait, is net zo netjes als iets waar ik een middag aan besteed zou hebben: beschreven, in versiebeheer,
met back-up, achter de juiste toegang. De agent maakt het snel, en Nix zorgt dat het nagebouwd kan worden.
