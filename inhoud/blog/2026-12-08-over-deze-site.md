+++
titel = "Over deze site: gewone HTML onder, shaders erboven"
datum = "2026-12-08"
samenvatting = "Hoe hendriks.pm in elkaar zit: een eigen Rust-generator voor indexeerbare HTML, een WebGL2-effectlaag en een FLEX-ontvanger in WebAssembly."
afbeelding = "blog-site.webp"
alt = "De homepage van hendriks.pm met het WebGL2-rasterlandschap achter de tekst"
tags = ["Rust", "WebAssembly", "WebGL2", "Architectuur"]
scene = "netwerk"
+++
Een portfoliosite moet twee heel verschillende lezers bedienen. De een wil in dertig seconden weten wat ik
gedaan heb en hoe ze me bereikt. De ander wil zien hoe ik bouw. Die eisen lijken elkaar te bijten: een
interactieve WebAssembly-app maakt indruk, maar is traag op een telefoon, slecht vindbaar en levert een leeg
voorbeeld op als iemand de link op LinkedIn deelt.

## De keuze: lagen in plaats van één app
Ik heb drie opties naast elkaar gelegd:

| Optie | Voordeel | Nadeel |
|---|---|---|
| Volledige WASM-app (Leptos/Yew) | maximale techdemo | inhoud achter een bundel, slecht vindbaar |
| Server-side rendering in Rust | vindbaar én Rust | altijd een serverproces voor een cv |
| Statische HTML + WASM-onderdelen | snel, vindbaar, simpel te hosten | interactie moet je bewust toevoegen |

Het werd de derde, met een extra laag erbovenop.

1. **De basis is gewone, semantische HTML.** Een klein Rust-programma (`bouw`) leest Markdown en TOML en
   schrijft kant-en-klare pagina's, met schema.org-gegevens, een sitemap en een Atom-feed. Formules zoals
   $E = mc^2$ worden tijdens het bouwen MathML, dus de browser hoeft geen KaTeX te laden. Zonder JavaScript
   werkt alles.
2. **Daarachter draait een WebGL2-shader** met vijf scènes die bij de secties passen: een rasterlandschap,
   een RF-waterval, een netwerk, een oscilloscoop en een sterrenveld. Hij rendert op halve resolutie, past
   zich aan als het apparaat het niet bijhoudt en staat stil bij "minder beweging".
3. **Interactie is opt-in.** Toets <kbd>S</kbd> schuift de tekst weg en geeft de effecten het hele scherm;
   <kbd>I</kbd> opent een inspector die laat zien hoe de pagina is opgebouwd: build-info, bundelgroottes,
   de GPU en wat een zoekmachine leest.

<figure class="foto breed">
<img src="/img/inspector.webp" alt="De System Inspector opengeklapt over de homepage, met build-info, bundelgroottes, GPU en fps" width="1280" height="800" loading="lazy">
<figcaption>De System Inspector (toets <kbd>I</kbd>) over de homepage: commit en bouwtijd, wat er geladen wordt en hoe snel de GPU tekent.</figcaption>
</figure>

Belangrijk detail: er staat geen verborgen tekst "voor Google" onder de effecten. Wat een zoekmachine leest
is precies wat een bezoeker ziet. Dat is niet alleen netjes, het voorkomt ook dat de site als misleidend wordt
gezien.

## Het lab
In het [lab](/lab/flex/) staat een vereenvoudigde FLEX-zender en -ontvanger, het protocol achter P2000. De
module is een paar tientallen kilobyte Rust zonder wasm-bindgen: de browser schrijft de tekst in het
geheugen van de module, roept `flex_stap()` aan en leest een spectrumrij en de ontvangen tekens terug. Alle
DSP (modulatie, FFT, FM-discriminator, symboolsynchronisatie, BCH(31,21)-foutcorrectie en de-interleaving)
zit in Rust; JavaScript tekent alleen.

Een mooie eigenschap van BCH(31,21) met een extra pariteitsbit: twee fouten per woord herstellen, drie
herkennen. De interleaving over acht woorden maakt daar een burst van zestien bits van die nog steeds
volledig te repareren is. In de proef zie je de omslag scherp: onder ongeveer 2 dB signaal-ruisverhouding
lukt de synchronisatie niet meer, vanaf 4 dB komt elk bericht foutloos door.

<figure class="foto breed">
<img src="/img/lab-flex.webp" alt="Het FLEX-lab: invoer voor een bericht, een schuif voor ruis, de waterval met twee tonen en de zachte bits van de ontvanger" width="1280" height="800" loading="lazy">
<figcaption>Het FLEX-lab: boven de waterval met de 0- en 1-toon, rechts de zachte bits, onder het ontvangen bericht.</figcaption>
</figure>

## Hosting
De site is een map statische bestanden in een NixOS-container op mijn eigen Proxmox-cluster, met Caddy
ervoor voor TLS. Een nieuwe versie uitrollen is `./bouw.sh` en één upload-commando.
