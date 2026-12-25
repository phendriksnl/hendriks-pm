+++
titel = "Mijn netwerk: drie locaties, één overlay"
datum = "2026-12-11"
samenvatting = "Hoe thuis, een tweede locatie en een cloudserver samen één netwerk vormen: ZeroTier met beheerde routes, split-DNS, één Caddy-voordeur met single sign-on en back-ups die kruiselings gaan."
afbeelding = "rack-netwerk.webp"
alt = "Het 10-inch rack bij avond: bovenop de 5G-router voor failover, binnenin de verlichte schermpjes van de controllers"
tags = ["Netwerk", "ZeroTier", "Proxmox", "NixOS", "Architectuur"]
scene = "netwerk"
+++
Mijn homelab staat niet op één plek. Er is een rack thuis in Sneek, een tweede locatie bij familie en een
cloudserver bij Hetzner. Ik wil ze kunnen beheren alsof het één netwerk is, zonder dat er thuis ook maar één
poort open hoeft te staan. Dit stuk beschrijft hoe dat in elkaar zit. Adressen en namen laat ik bewust weg;
het gaat om de opbouw.

<figure class="schema">
<svg viewBox="0 0 720 380" role="img" aria-label="Schema: internet komt binnen bij de cloudserver; drie locaties en de laptop en telefoon zijn verbonden via een ZeroTier-overlay; back-ups gaan kruiselings tussen thuis en de tweede locatie">
<defs><marker id="nw-pijl" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L8 4L0 8z" fill="#4fd6c8"/></marker></defs>
<g font-family="ui-monospace,monospace" font-size="12" fill="#d9e0e8">
<rect x="20" y="24" width="150" height="46" rx="6" fill="rgba(255,181,71,.08)" stroke="#ffb547"/>
<text x="34" y="44">internet</text><text x="34" y="60" fill="#93a1b0">alleen :443 → cloud</text>
<path d="M170 47H262" stroke="#ffb547" marker-end="url(#nw-pijl)"/>
<rect x="270" y="14" width="200" height="88" rx="6" fill="rgba(79,214,200,.06)" stroke="#4fd6c8"/>
<text x="284" y="34">cloud (Hetzner)</text><text x="284" y="52" fill="#93a1b0">Caddy: TLS + voordeur</text><text x="284" y="68" fill="#93a1b0">oauth2-proxy → SSO</text><text x="284" y="84" fill="#93a1b0">Proxmox-node · DNS</text>
<ellipse cx="360" cy="196" rx="230" ry="38" fill="none" stroke="#4fd6c8" stroke-dasharray="6 5"/>
<text x="360" y="192" text-anchor="middle" fill="#4fd6c8">ZeroTier-overlay</text><text x="360" y="208" text-anchor="middle" fill="#93a1b0">beheerde routes naar elk LAN</text>
<path d="M370 102V158" stroke="#4fd6c8"/>
<rect x="20" y="276" width="260" height="88" rx="6" fill="rgba(79,214,200,.06)" stroke="#4fd6c8"/>
<text x="34" y="296">thuis (Sneek)</text><text x="34" y="314" fill="#93a1b0">Proxmox · Home Assistant</text><text x="34" y="330" fill="#93a1b0">Kanidm (accounts) · back-ups</text><text x="34" y="346" fill="#93a1b0">CoreMP135 · UPS · 5G-failover</text>
<rect x="440" y="276" width="260" height="88" rx="6" fill="rgba(79,214,200,.06)" stroke="#4fd6c8"/>
<text x="454" y="296">tweede locatie</text><text x="454" y="314" fill="#93a1b0">Proxmox · NixOS-containers</text><text x="454" y="330" fill="#93a1b0">back-ups · deze website</text><text x="454" y="346" fill="#93a1b0">DHCP met klassenloze routes</text>
<path d="M190 276L250 228" stroke="#4fd6c8"/><path d="M530 276L470 228" stroke="#4fd6c8"/>
<path d="M280 352H440" stroke="#ffb547" stroke-dasharray="4 4"/><text x="360" y="346" text-anchor="middle" fill="#ffb547" font-size="11">back-ups kruiselings</text>
<rect x="548" y="24" width="152" height="46" rx="6" fill="none" stroke="#93a1b0" stroke-dasharray="3 3"/>
<text x="562" y="44">laptop · telefoon</text><text x="562" y="60" fill="#93a1b0">overal lid</text>
<path d="M600 70L540 162" stroke="#93a1b0" stroke-dasharray="3 3"/>
</g></svg>
<figcaption>Verkeer van buiten komt alleen binnen bij de cloudserver. Al het andere loopt over de overlay.</figcaption>
</figure>

## De overlay: ZeroTier met beheerde routes
De drie Proxmox-nodes zijn lid van één ZeroTier-netwerk en vormen daarover samen één Proxmox-cluster. Mijn
laptop, telefoon en de CoreMP135 in de meterkast zijn ook lid. De ZeroTier-controller deelt *managed routes* uit:
voor elk locatie-LAN wijst hij de node van die locatie aan als router. Elk lid van de overlay kan zo elk apparaat
op elke locatie bereiken, ook vanaf de telefoon op 4G.

De nodes sturen het verkeer door en doen NAT naar hun eigen LAN. Daardoor hoeft een printer of thermostaat
niets van de andere locaties te weten om te kunnen antwoorden. Andersom ligt het anders: wil een gewoon apparaat
op het LAN zelf naar een andere locatie, dan heeft het een route nodig.
- **Thuis** staan die als statische routes in de router.
- **Op de tweede locatie** geeft de Proxmox-node ze via DHCP mee (optie 121, *classless static routes*). De
  standaardgateway blijft de gewone router. Valt de node uit, dan werkt internet dus gewoon door en verdwijnt
  alleen de route naar de andere locaties.

Een les die ik onderweg leerde: Debian 13 leest `/etc/sysctl.conf` niet meer. Op één node stond IP-forwarding
daardoor stil uit, en er kwam geen foutmelding. Die instelling staat nu in een eigen bestand in
`/etc/sysctl.d/`.

## DNS: elke locatie haar eigen zone
Elke node draait dnsmasq en is gezaghebbend voor de zone van zijn eigen locatie. Vragen over de zones van de
andere locaties stuurt hij over de overlay door naar de node die erover gaat. Publieke namen gaan via stubby met
DNS-over-TLS naar een filterende resolver, zodat de nodes hun DNS-vragen niet onversleuteld naar buiten sturen. De
ZeroTier-controller deelt dezelfde DNS-servers uit aan de leden. Mijn laptop en telefoon kennen de interne namen
daardoor overal.

Ook hier een valkuil: Android gebruikt een ingestelde *privé-DNS* altijd eerst, nog vóór de DNS van de VPN. Die
moet op automatisch staan, anders lossen interne namen niet op.

## mDNS over de locaties heen
Printers, Chromecasts en AirPlay-apparaten maken zich bekend via mDNS, en dat komt van zichzelf niet buiten het
eigen LAN. Elke node draait een Avahi-reflector op het LAN en op de overlay. Thuis kan ik daardoor de printer op
de tweede locatie gewoon in het printmenu kiezen.

## Eén voordeur: Caddy en single sign-on
Alleen de cloudserver is vanaf internet bereikbaar. Zijn firewall weigert standaard alles. Caddy haalt de
certificaten op bij Let's Encrypt en stuurt elke site via de overlay door naar de container waar hij echt draait,
thuis of op de tweede locatie. Bij geen van beide locaties staat een poort open.

Diensten zonder eigen degelijke login staan achter `forward_auth`. Caddy vraagt dan eerst aan oauth2-proxy of de
bezoeker ingelogd is, en oauth2-proxy laat dat via OIDC met PKCE controleren door Kanidm, mijn eigen
identity-provider. Proxmox gebruikt dezelfde accounts. Eén account en één login dus, met groepen die bepalen wie
waar bij mag. Openbare sites, zoals deze, gaan rechtstreeks.

## Declaratief neerzetten
Nieuwe diensten zijn NixOS-containers, beschreven in een Nix-flake. Een dienst toevoegen is één regel in de
lijst met hosts en één commando. Dat bouwt het containersjabloon, maakt de container aan op de juiste node, zet het
DNS-record en voegt de Caddy-site toe. Deze website is zo neergezet. Doordat alles in git staat, kan ik elke
container zo opnieuw opbouwen.

## Back-ups en stroom
Thuis en op de tweede locatie draait een Proxmox Backup Server. Elke nacht maken die back-ups van hun eigen
locatie en synchroniseren ze die daarna naar elkaar. Zo staat er altijd een kopie op een andere plek. Het rack
thuis hangt aan een UPS, en naast de vaste lijn is er 5G als failover. De status van de UPS staat op de
berichtenbus, zodat de rest van het systeem op stroomuitval kan reageren.

## Wat ik eruit meeneem
Het meeste werk zat niet in de tunnel zelf. Het zat in de randen: wie welke route kent, welke resolver als eerste
antwoordt, en wat er gebeurt als één node wegvalt. Elke keuze die ik maakte, staat met de reden erbij in de
documentatie van het homelab. Zo kan ik het over een jaar nog uitleggen, en kan iemand anders het overnemen.
