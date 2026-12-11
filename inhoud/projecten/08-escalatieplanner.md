+++
titel = "EscalatiePlanner en Kijkkring: uitjes plannen en films aanraden in je groep"
kort = "Van \"we moeten echt eens afspreken\" naar een datum in de agenda, met een AI-planner. Kijkkring voegt een Stremio-addon toe waarmee vrienden elkaar films en series aanraden."
status = "Live; Kijkkring in testfase"
url = "https://escalatieplanner.nl"
afbeelding = "escalatieplanner.webp"
rol = "Ontwerp en bouw"
stack = ["Laravel", "Vue 3", "Inertia", "Tailwind", "SQLite", "FrankenPHP", "RabbitMQ", "Stremio-addon", "Nix"]
domeinen = ["software"]
scene = "sterren"
+++
Een groepsplanner voor uitjes met vrienden. Iemand start een groep, deelt de link, en iedereen doet mee met alleen
een naam en een pincode. Er zijn geen accounts nodig.

## Waarom die naam
Ik zit in een WhatsApp-groep met oud-klasgenoten, waarmee we een reünie hebben gehad. Heel gezellig, maar
helemaal los zijn we niet gegaan: het is niet *geëscaleerd*. Deze planner moet daar verandering in brengen.
De naam knipoogt ook naar de bekende meme
["That escalated quickly"](https://knowyourmeme.com/memes/that-escalated-quickly) van Ron Burgundy uit
*Anchorman*. Van "we moeten echt eens afspreken" naar een datum in de agenda, en als het meezit ook nog een
avond die uit de hand loopt.

## EscalatiePlanner
- **Beschikbaarheid:** iedereen geeft beschikbaarheid, voorkeursdagen en blokkades op.
- **Interesses en tips:** van bordspellen tot fine dining, met links naar restaurants en activiteiten.
- **AI-planner:** met één druk op de knop maakt een taalmodel (via OpenRouter) er een concreet plan van.
- **Uitjes:** met reacties en foto's, berichten die iedereen via mail of WhatsApp alarmeren, en iCal-feeds zodat
  bevestigde uitjes vanzelf in ieders agenda staan.

Laravel 13 met Inertia en Vue 3 aan de voorkant en SQLite als database. Achtergrondtaken lopen via RabbitMQ, en
FrankenPHP serveert de app. Het geheel is verpakt als Nix-pakket met een NixOS-module.

## Kijkkring: dezelfde planner, met films en series
Kijkkring is EscalatiePlanner met een extra onderdeel **Kijken**, dat per groep aan kan. Het is bedoeld voor
groepjes die elkaar films en series aanraden.
- **Lijsten:** je houdt bij wat je wilt zien en wat je gezien hebt, met 1 tot 5 sterren, een
  aanrader-vlag en een opmerking. Posters, genres, IMDb-score en trailer komen automatisch mee.
- **Stremio-addon:** elk lid krijgt een persoonlijke, geheime addon-link voor Stremio. Daarin staan rijen als
  *Alle vrienden*, *Mijn wil-zien* en één rij per vriend die je volgt. De tips van je vrienden staan zo gewoon
  tussen je films en series in Stremio. Een tip is iets wat iemand met 4 of meer sterren gezien heeft, of als
  aanrader gemarkeerd heeft.
- **Wie is waar:** de voortgang per serie, met de hand of automatisch via Trakt, zodat je ziet wie bij welke
  aflevering is.
- **Filmavond:** een filmavond plannen als uitje, titels aandragen en stemmen. De gekozen film staat met IMDb- en
  trailerlink in de agenda.
- **Importeren:** vanuit een IMDb-export of een openbaar Trakt-profiel.
- **"Wat kijken we?":** de AI doet suggesties voor wie er die avond is. Naar het model gaan alleen voornamen,
  titels, genres en sterren.

Kijkkring draait als test op [kijkkring.barfu.nl](https://kijkkring.barfu.nl), naast de productieversie.
