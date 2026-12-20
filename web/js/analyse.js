// Eerste-partij bezoekersstatistiek voor hendriks.pm.
// Stuurt alleen een anonieme bezoekers-ID (localStorage), pad, apparaat- en herkomstgegevens.
// Geen cookies, geen externe partijen; respecteert Do Not Track / Global Privacy Control.

const SLEUTEL = "hp_bezoeker";
const EINDPUNT = "/api/analyse";

function magMeten() {
  if (navigator.doNotTrack === "1" || navigator.globalPrivacyControl === true) return false;
  if (window.location.pathname.startsWith("/inzicht")) return false;
  return true;
}

function nieuwId() {
  if (globalThis.crypto?.randomUUID) return crypto.randomUUID();
  const bytes = new Uint8Array(16);
  if (globalThis.crypto?.getRandomValues) crypto.getRandomValues(bytes);
  else for (let i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256);
  bytes[6] = (bytes[6] & 0x0f) | 0x40;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

function leesBezoeker() {
  try {
    const bestaand = localStorage.getItem(SLEUTEL);
    if (bestaand && /^[A-Za-z0-9_-]{8,64}$/.test(bestaand)) return bestaand;
    const nieuw = nieuwId();
    localStorage.setItem(SLEUTEL, nieuw);
    return nieuw;
  } catch {
    return nieuwId();
  }
}

function bewaarBezoeker(id) {
  if (!/^[A-Za-z0-9_-]{8,64}$/.test(id || "")) return;
  try {
    if (localStorage.getItem(SLEUTEL) !== id) localStorage.setItem(SLEUTEL, id);
  } catch {
    // localStorage geblokkeerd: alleen deze pagina gebruiken
  }
}

function stuur(pad, data, beacon = false) {
  const body = JSON.stringify(data);
  if (beacon && navigator.sendBeacon) {
    try {
      if (navigator.sendBeacon(`${EINDPUNT}/${pad}`, new Blob([body], { type: "application/json" }))) return;
    } catch {
      // val terug op fetch
    }
  }
  fetch(`${EINDPUNT}/${pad}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body,
    keepalive: true,
    credentials: "same-origin",
  }).catch(() => {});
}

if (magMeten()) {
  let bezoeker = leesBezoeker();
  let weergave = null;
  let actiefSinds = document.visibilityState === "visible" ? performance.now() : null;
  let actieveMs = 0;
  let maxScroll = 0;
  let scrollGepland = false;

  const params = new URLSearchParams(window.location.search);
  const utm = (naam) => (params.get(naam) || "").slice(0, 100);
  const scherm = typeof screen !== "undefined" ? `${screen.width}x${screen.height}` : "";

  function huidigeDuur() {
    let totaal = actieveMs;
    if (actiefSinds !== null) totaal += performance.now() - actiefSinds;
    return Math.max(0, Math.round(totaal));
  }

  function meetScroll() {
    scrollGepland = false;
    const doc = document.documentElement;
    const hoogte = doc.scrollHeight - window.innerHeight;
    if (hoogte <= 2) {
      maxScroll = 100;
      return;
    }
    const pct = Math.round((window.scrollY / hoogte) * 100);
    maxScroll = Math.max(maxScroll, Math.min(100, Math.max(0, pct)));
  }

  function stuurVerblijf(beacon) {
    if (!weergave) return;
    stuur("verblijf", { bezoeker, weergave, duur: huidigeDuur(), scroll: maxScroll }, beacon);
  }

  // Paginaweergave: het antwoord bevat de definitieve bezoekers- en weergave-ID's.
  fetch(`${EINDPUNT}/bezoek`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      bezoeker,
      pad: window.location.pathname || "/",
      titel: document.title || "",
      verwijzer: document.referrer || "",
      taal: navigator.language || "",
      scherm,
      utm_bron: utm("utm_source"),
      utm_medium: utm("utm_medium"),
      utm_campagne: utm("utm_campaign"),
    }),
    keepalive: true,
    credentials: "same-origin",
  })
    .then((r) => (r.ok && r.status !== 204 ? r.json() : null))
    .then((antwoord) => {
      if (antwoord?.weergave) {
        weergave = antwoord.weergave;
        if (antwoord.bezoeker) {
          bezoeker = antwoord.bezoeker;
          bewaarBezoeker(bezoeker);
        }
        meetScroll();
      }
    })
    .catch(() => {});

  window.addEventListener(
    "scroll",
    () => {
      if (scrollGepland) return;
      scrollGepland = true;
      requestAnimationFrame(meetScroll);
    },
    { passive: true },
  );

  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "hidden") {
      if (actiefSinds !== null) {
        actieveMs += performance.now() - actiefSinds;
        actiefSinds = null;
      }
      stuurVerblijf(true);
    } else if (actiefSinds === null) {
      actiefSinds = performance.now();
    }
  });

  window.addEventListener("pagehide", () => {
    if (actiefSinds !== null) {
      actieveMs += performance.now() - actiefSinds;
      actiefSinds = null;
    }
    stuurVerblijf(true);
  });

  window.addEventListener("pageshow", (e) => {
    if (e.persisted && actiefSinds === null) actiefSinds = performance.now();
  });

  // Doorkliks naar externe sites, mailadressen en downloads (pdf, docx, odt, zip).
  document.addEventListener(
    "click",
    (e) => {
      const link = e.target.closest?.("a[href]");
      if (!link) return;
      const href = link.href;
      if (!href) return;
      let doel = href;
      let soort = "";
      if (href.startsWith("mailto:")) {
        soort = "mail";
      } else {
        let url;
        try {
          url = new URL(href, window.location.href);
        } catch {
          return;
        }
        if (url.origin === window.location.origin) {
          if (/\.(pdf|docx?|odt|rtf|zip)$/i.test(url.pathname)) soort = "download";
          else return;
        } else if (url.protocol === "http:" || url.protocol === "https:") {
          soort = "extern";
        } else {
          return;
        }
      }
      stuur("klik", { bezoeker, pad: window.location.pathname || "/", doel: doel.slice(0, 400), soort }, true);
    },
    true,
  );
}
