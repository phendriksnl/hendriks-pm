// Inloggen voor het privé-dashboard van hendriks.pm (/inzicht/).

const form = document.getElementById("login-form");
const gebruikerVeld = document.getElementById("gebruiker");
const wachtwoordVeld = document.getElementById("wachtwoord");
const knop = document.getElementById("login-knop");
const fout = document.getElementById("login-fout");

function toonFout(tekst) {
  fout.textContent = tekst;
  fout.hidden = false;
}

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  fout.hidden = true;
  const gebruiker = gebruikerVeld.value.trim();
  const wachtwoord = wachtwoordVeld.value;
  if (!gebruiker || !wachtwoord) {
    toonFout("Vul je gebruikersnaam en wachtwoord in.");
    return;
  }
  knop.disabled = true;
  const oud = knop.textContent;
  knop.textContent = "Bezig…";
  try {
    const antwoord = await fetch("/api/analyse/inloggen", {
      method: "POST",
      credentials: "same-origin",
      headers: { "Content-Type": "application/json", Accept: "application/json" },
      body: JSON.stringify({ gebruiker, wachtwoord }),
    });
    if (antwoord.ok) {
      window.location.replace("/inzicht/");
      return;
    }
    let bericht = "Onjuiste gebruikersnaam of wachtwoord.";
    try {
      const data = await antwoord.json();
      if (data?.fout) bericht = data.fout;
    } catch { /* geen JSON */ }
    toonFout(bericht);
    wachtwoordVeld.select?.();
  } catch {
    toonFout("Geen verbinding met de server. Probeer het opnieuw.");
  } finally {
    knop.disabled = false;
    knop.textContent = oud;
  }
});
