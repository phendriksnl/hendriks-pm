// Dashboard voor hendriks.pm/inzicht. Geen externe bibliotheken; alle data komt van /api/analyse/*.

const $ = (id) => document.getElementById(id);
const TZ = "Europe/Amsterdam";
let huidigeDagen = 30;
let data = null;
let laadBezig = false;
let detailToken = 0;
let vorigeFocus = null;

const getalFmt = new Intl.NumberFormat("nl-NL");
const getal = (n) => getalFmt.format(Number(n) || 0);
const pct = (n) => `${(Number(n) || 0).toLocaleString("nl-NL", { maximumFractionDigits: 1 })}%`;

const landNamen = (() => {
  try {
    return new Intl.DisplayNames(["nl"], { type: "region" });
  } catch {
    return null;
  }
})();

const datumFmt = new Intl.DateTimeFormat("nl-NL", { timeZone: TZ, day: "numeric", month: "short", year: "numeric" });
const datumTijdFmt = new Intl.DateTimeFormat("nl-NL", { timeZone: TZ, day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
const tijdFmt = new Intl.DateTimeFormat("nl-NL", { timeZone: TZ, hour: "2-digit", minute: "2-digit" });
const volledigFmt = new Intl.DateTimeFormat("nl-NL", { timeZone: TZ, dateStyle: "medium", timeStyle: "short" });

function esc(s) {
  return String(s ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function fmtDuur(ms) {
  const n = Math.max(0, Number(ms) || 0);
  if (n < 1000) return "0s";
  const s = Math.round(n / 1000);
  if (s < 60) return `${s}s`;
  const m = Math.floor(s / 60);
  const r = s % 60;
  if (m < 60) return r ? `${m}m ${r}s` : `${m}m`;
  const u = Math.floor(m / 60);
  return `${u}u ${m % 60}m`;
}

function fmtDatum(ms) {
  try { return datumFmt.format(new Date(ms)); } catch { return ""; }
}
function fmtDatumTijd(ms) {
  try { return datumTijdFmt.format(new Date(ms)); } catch { return ""; }
}
function fmtTijd(ms) {
  try { return tijdFmt.format(new Date(ms)); } catch { return ""; }
}
function fmtVolledig(ms) {
  try { return volledigFmt.format(new Date(ms)); } catch { return ""; }
}
function fmtRelatief(ms) {
  const sec = Math.max(0, Math.round((Date.now() - ms) / 1000));
  if (sec < 45) return "net nu";
  const min = Math.round(sec / 60);
  if (min < 60) return `${min} min geleden`;
  const uur = Math.round(min / 60);
  if (uur < 24) return `${uur} uur geleden`;
  const dag = Math.round(uur / 24);
  if (dag < 7) return `${dag} dag${dag === 1 ? "" : "en"} geleden`;
  return fmtDatum(ms);
}

function landNaam(code, fallback) {
  if (code && code.length === 2 && landNamen) {
    try {
      const naam = landNamen.of(code.toUpperCase());
      if (naam && naam !== code) return naam;
    } catch { /* ongeldige code */ }
  }
  return fallback || code || "Onbekend";
}

function vlag(code) {
  if (!/^[A-Za-z]{2}$/.test(code || "")) return "";
  const c = code.toUpperCase();
  return String.fromCodePoint(0x1f1e6 + c.charCodeAt(0) - 65, 0x1f1e6 + c.charCodeAt(1) - 65);
}

function hostVanUrl(url) {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return "";
  }
}

function veiligeUrl(url) {
  try {
    const u = new URL(url, window.location.origin);
    if (["http:", "https:", "mailto:"].includes(u.protocol)) return u.href;
  } catch { /* ongeldig */ }
  return "";
}

function padLink(pad) {
  const schoon = String(pad || "/");
  const href = schoon.startsWith("/") && !schoon.startsWith("//") ? veiligeUrl(schoon) : "";
  return href
    ? `<a class="pad" href="${esc(href)}" target="_blank" rel="noopener noreferrer">${esc(schoon)}</a>`
    : `<span class="pad">${esc(schoon)}</span>`;
}

function apparaatNaam(type) {
  return { desktop: "Desktop", mobiel: "Mobiel", tablet: "Tablet", onbekend: "Onbekend" }[type] || type || "Onbekend";
}

function soortNaam(soort) {
  return { extern: "extern", download: "download", mail: "e-mail" }[soort] || soort || "";
}

function verkortId(id) {
  return `#${String(id || "").slice(0, 8)}`;
}

function deltaHtml(huidig, oud, beterOmhoog = true) {
  if (oud == null) return "";
  if (!oud) return huidig > 0 ? `<span class="omhoog">nieuw</span>` : `<span class="gelijk">–</span>`;
  const verschil = ((huidig - oud) / oud) * 100;
  if (Math.abs(verschil) < 0.5) return `<span class="gelijk">gelijk</span>`;
  const omhoog = verschil > 0;
  const goed = omhoog === beterOmhoog;
  return `<span class="${goed ? "omhoog" : "omlaag"}">${omhoog ? "▲" : "▼"} ${pct(Math.abs(verschil))}</span> t.o.v. vorige periode`;
}

// ───────────────────────── laden ─────────────────────────

function toonStatus(tekst, fout = false) {
  const el = $("status");
  el.textContent = tekst;
  el.classList.toggle("fout", fout);
}

async function laad() {
  if (laadBezig) return;
  laadBezig = true;
  toonStatus("Laden…");
  try {
    const antwoord = await fetch(`/api/analyse/dashboard?dagen=${huidigeDagen}`, {
      credentials: "same-origin",
      headers: { Accept: "application/json" },
      cache: "no-store",
    });
    if (antwoord.status === 401) {
      // Sessie verlopen of uitgelogd: naar de loginpagina.
      window.location.replace("/inzicht/");
      return;
    }
    if (!antwoord.ok) throw new Error(`De server gaf status ${antwoord.status}.`);
    data = await antwoord.json();
    $("melding").hidden = true;
    renderAlles();
    toonStatus(`Bijgewerkt ${fmtTijd(data.gegenereerd)} · vernieuwt elke 60 s`);
  } catch (e) {
    const melding = $("melding");
    melding.textContent = `Dashboard laden mislukt: ${e.message || "onbekende fout"}`;
    melding.hidden = false;
    toonStatus("Bijwerken mislukt", true);
  } finally {
    laadBezig = false;
  }
}

function renderAlles() {
  if (!data) return;
  renderKpis();
  renderGrafiek();
  renderWaar();
  renderWanneer();
  renderWie();
  renderRecent();
  renderPaginas();
  renderBronnen();
  renderApparaten();
  renderKlikken();
}

// ───────────────────────── KPI's ─────────────────────────

function renderKpis() {
  const t = data.totalen;
  const v = t.vorige;
  const kaarten = [
    {
      label: "Bezoekers",
      waarde: getal(t.bezoekers),
      kleur: "var(--amber)",
      detail: `${getal(t.nieuw)} nieuw · ${getal(t.terugkerend)} terugkerend`,
      extra: deltaHtml(t.bezoekers, v?.bezoekers, true),
    },
    {
      label: "Sessies",
      waarde: getal(t.sessies),
      kleur: "var(--cyaan)",
      extra: deltaHtml(t.sessies, v?.sessies, true),
    },
    {
      label: "Paginaweergaven",
      waarde: getal(t.paginaweergaven),
      kleur: "var(--blauw)",
      extra: deltaHtml(t.paginaweergaven, v?.paginaweergaven, true),
    },
    {
      label: "Gem. sessieduur",
      waarde: fmtDuur(t.gem_sessieduur_ms),
      kleur: "var(--cyaan)",
      extra: deltaHtml(t.gem_sessieduur_ms, v?.gem_sessieduur_ms, true),
    },
    {
      label: "Bounce",
      waarde: pct(t.bounce_pct),
      kleur: "var(--amber)",
      extra: deltaHtml(t.bounce_pct, v?.bounce_pct, false),
    },
    {
      label: "Doorkliks",
      waarde: getal(t.klikken),
      kleur: "var(--blauw)",
      extra: deltaHtml(t.klikken, v?.klikken, true),
    },
  ];
  $("kpis").innerHTML = kaarten
    .map(
      (k) => `<article class="kpi" style="--k:${k.kleur}">
        <p class="label">${esc(k.label)}</p>
        <div class="waarde">${esc(k.waarde)}</div>
        ${k.detail ? `<div class="detail">${esc(k.detail)}</div>` : ""}
        ${k.extra ? `<div class="detail">${k.extra}</div>` : ""}
      </article>`,
    )
    .join("");
}

// ───────────────────────── grafiek ─────────────────────────

function renderGrafiek() {
  const reeks = data.reeks || [];
  const W = 840, H = 270, mL = 42, mR = 16, mT = 18, mB = 36;
  const pw = W - mL - mR, ph = H - mT - mB;
  const maxLijn = Math.max(1, ...reeks.map((r) => Math.max(r.bezoekers, r.sessies)));
  const maxBalk = Math.max(1, ...reeks.map((r) => r.paginaweergaven));
  const x = (i) => mL + (reeks.length <= 1 ? pw / 2 : ((i + 0.5) / reeks.length) * pw);
  const yL = (v) => mT + ph - (v / maxLijn) * ph;
  const barW = Math.max(2, Math.min(18, (pw / Math.max(1, reeks.length)) * 0.56));
  const heeftData = reeks.some((r) => r.bezoekers || r.sessies || r.paginaweergaven);

  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="Grafiek van bezoek over tijd">`;
  for (let k = 0; k <= 4; k++) {
    const y = mT + ph - (ph * k) / 4;
    const waarde = Math.round((maxLijn * k) / 4);
    svg += `<line class="rasterlijn" x1="${mL}" y1="${y.toFixed(1)}" x2="${W - mR}" y2="${y.toFixed(1)}"></line>`;
    svg += `<text class="as-tekst" x="${mL - 8}" y="${(y + 4).toFixed(1)}" text-anchor="end">${waarde}</text>`;
  }
  reeks.forEach((r, i) => {
    const h = (r.paginaweergaven / maxBalk) * ph;
    if (h > 0) {
      svg += `<rect class="balk" x="${(x(i) - barW / 2).toFixed(1)}" y="${(mT + ph - h).toFixed(1)}" width="${barW.toFixed(1)}" height="${h.toFixed(1)}" rx="2"><title>${esc(r.volledig)}: ${r.paginaweergaven} paginaweergaven</title></rect>`;
    }
  });
  const lijnen = [
    { sleutel: "bezoekers", klasse: "bezoekers" },
    { sleutel: "sessies", klasse: "sessies" },
  ];
  for (const lijn of lijnen) {
    if (reeks.length > 1) {
      const punten = reeks.map((r, i) => `${x(i).toFixed(1)},${yL(r[lijn.sleutel]).toFixed(1)}`).join(" ");
      svg += `<polyline class="lijn lijn-${lijn.klasse}" points="${punten}"></polyline>`;
    }
    reeks.forEach((r, i) => {
      svg += `<circle class="punt punt-${lijn.klasse}" cx="${x(i).toFixed(1)}" cy="${yL(r[lijn.sleutel]).toFixed(1)}" r="${reeks.length > 90 ? 2 : 3}"><title>${esc(r.volledig)}: ${r[lijn.sleutel]} ${lijn.sleutel}</title></circle>`;
    });
  }
  const stap = Math.max(1, Math.ceil(reeks.length / 8));
  reeks.forEach((r, i) => {
    if (i % stap !== 0 && i !== reeks.length - 1) return;
    if (i === reeks.length - 1 && i % stap !== 0 && reeks.length - 1 - Math.floor(i / stap) * stap < Math.ceil(stap / 2)) return;
    svg += `<text class="as-tekst" x="${x(i).toFixed(1)}" y="${H - 10}" text-anchor="middle">${esc(r.label)}</text>`;
  });
  if (!heeftData) {
    svg += `<text class="leeg-tekst" x="${mL + pw / 2}" y="${mT + ph / 2}">Nog geen bezoeken in deze periode</text>`;
  }
  svg += "</svg>";
  $("grafiek").innerHTML = svg;
}

// ───────────────────────── lijsten ─────────────────────────

function renderLijst(id, items, mapper, leegTekst = "Nog geen gegevens.") {
  const el = $(id);
  if (!el) return;
  if (!items || !items.length) {
    el.innerHTML = `<p class="leeg">${esc(leegTekst)}</p>`;
    return;
  }
  const gemapt = items.map(mapper);
  const top = Math.max(1, ...gemapt.map((m) => Number(m.waarde) || 0));
  el.innerHTML = gemapt
    .map((m) => {
      const breedte = Math.max(2, Math.min(100, Math.round(((Number(m.waarde) || 0) / top) * 100)));
      return `<div class="lijst-rij">
        <span class="naam">${m.naam}${m.sub ? `<span class="sub-naam">${m.sub}</span>` : ""}</span>
        <span class="aantal"><strong>${esc(m.aantal)}</strong> ${esc(m.eenheid || "")}</span>
        <div class="lijst-balk"><span style="width:${breedte}%"></span></div>
      </div>`;
    })
    .join("");
}

function renderWaar() {
  const w = data.waar;
  renderLijst("landen", w.landen, (l) => ({
    naam: `${vlag(l.land_code)} ${esc(landNaam(l.land_code, l.naam))}`.trim(),
    sub: `· ${getal(l.sessies)} sessies`,
    aantal: getal(l.bezoekers),
    eenheid: "bezoekers",
    waarde: l.bezoekers,
  }), "Nog geen locaties bekend.");
  renderLijst("steden", w.steden, (s) => ({
    naam: `${vlag(s.land_code)} ${esc(s.stad)}`.trim(),
    sub: `· ${[s.regio, landNaam(s.land_code, s.naam)].filter(Boolean).map(esc).join(", ")}`,
    aantal: getal(s.bezoekers),
    eenheid: "bezoekers",
    waarde: s.bezoekers,
  }), "Nog geen steden bekend.");
  renderLijst("organisaties", w.organisaties, (o) => ({
    naam: esc(o.organisatie || "Onbekend netwerk"),
    sub: o.asn ? `· ${esc(o.asn)}` : "",
    aantal: getal(o.bezoekers),
    eenheid: "bezoekers",
    waarde: o.bezoekers,
  }), "Nog geen netwerken bekend.");
}

// ───────────────────────── wanneer ─────────────────────────

function renderWanneer() {
  const w = data.wanneer;
  const dagen = ["ma", "di", "wo", "do", "vr", "za", "zo"];
  const maxCel = Math.max(1, ...w.heatmap.flat());
  let html = `<div class="heatmap" role="img" aria-label="Heatmap van sessies per weekdag en uur">`;
  html += `<span></span>`;
  for (let u = 0; u < 24; u++) html += `<span class="hm-kop">${u % 3 === 0 ? String(u).padStart(2, "0") : ""}</span>`;
  let drukste = { waarde: 0, dag: 0, uur: 0 };
  for (let d = 0; d < 7; d++) {
    html += `<span class="hm-dag">${dagen[d]}</span>`;
    for (let u = 0; u < 24; u++) {
      const waarde = w.heatmap[d][u];
      if (waarde > drukste.waarde) drukste = { waarde, dag: d, uur: u };
      const titel = `${dagen[d]} ${String(u).padStart(2, "0")}:00–${String((u + 1) % 24).padStart(2, "0")}:00 · ${waarde} sessie${waarde === 1 ? "" : "s"}`;
      if (waarde > 0) {
        const alpha = (0.16 + 0.78 * (waarde / maxCel)).toFixed(2);
        html += `<span class="hm-cel" title="${esc(titel)}" style="background:rgba(255,181,71,${alpha})"></span>`;
      } else {
        html += `<span class="hm-cel" title="${esc(titel)}"></span>`;
      }
    }
  }
  html += `</div>`;
  $("heatmap").innerHTML = html;
  $("drukste-moment").textContent = drukste.waarde
    ? `Drukste moment: ${dagen[drukste.dag]} ${String(drukste.uur).padStart(2, "0")}:00–${String((drukste.uur + 1) % 24).padStart(2, "0")}:00 (${drukste.waarde} sessies)`
    : "Nog geen sessies in deze periode";

  const maxDag = Math.max(1, ...w.weekdagen);
  $("weekdagen").innerHTML = dagen
    .map((dag, i) => {
      const aantal = w.weekdagen[i];
      const breedte = Math.round((aantal / maxDag) * 100);
      return `<div class="balk-rij"><span>${dag}</span><div class="spoor"><span style="width:${aantal ? Math.max(2, breedte) : 0}%"></span></div><span>${aantal}</span></div>`;
    })
    .join("");

  const maxUur = Math.max(1, ...w.uren);
  $("uren").innerHTML = w.uren
    .map((aantal, uur) => {
      const breedte = Math.round((aantal / maxUur) * 100);
      return `<div class="balk-rij" title="${String(uur).padStart(2, "0")}:00 · ${aantal} sessies"><span>${String(uur).padStart(2, "0")}</span><div class="spoor"><span style="width:${aantal ? Math.max(2, breedte) : 0}%"></span></div><span>${aantal}</span></div>`;
    })
    .join("");
}

// ───────────────────────── wie ─────────────────────────

function wieZoektekst(v) {
  return [
    v.id, v.stad, v.regio, landNaam(v.land_code, v.land), v.organisatie, v.asn, v.browser, v.browser_versie,
    v.os, v.os_versie, v.toestel, apparaatNaam(v.toestel_type), v.bron, v.laatste_bron, v.campagne,
    hostVanUrl(v.verwijzer), v.terugkerend ? "terugkerend" : "nieuw",
  ].join(" ").toLowerCase();
}

function renderWie() {
  const wie = data.wie || [];
  const zoek = ($("zoek").value || "").trim().toLowerCase();
  const zichtbaar = zoek ? wie.filter((v) => wieZoektekst(v).includes(zoek)) : wie;
  const basis = "Anonieme bezoekers in deze periode, meest recent eerst. Klik op een bezoeker voor de volledige tijdlijn.";
  $("wie-sub").textContent = `${basis} ${zichtbaar.length} van ${wie.length} zichtbaar${wie.length >= 500 ? " (max. 500 meest recente)" : ""}.`;

  $("wie-body").innerHTML = zichtbaar
    .map((v) => {
      const locatie = v.stad
        ? `${vlag(v.land_code)} ${esc(v.stad)}`.trim()
        : `${vlag(v.land_code)} ${esc(landNaam(v.land_code, v.land))}`.trim() || "Onbekend";
      const landRegel = [v.regio, landNaam(v.land_code, v.land)].filter(Boolean).map(esc).join(" · ");
      const netwerk = v.organisatie ? esc(v.organisatie) : "Onbekend netwerk";
      const netwerkSub = v.asn ? esc(v.asn) : "";
      const browser = `${v.browser || "Onbekend"} ${v.browser_versie || ""}`.trim();
      const os = `${v.os || "Onbekend"} ${v.os_versie || ""}`.trim();
      const bron = v.bron || "Onbekend";
      const bronSub = [v.laatste_bron && v.laatste_bron !== v.bron ? `laatst: ${v.laatste_bron}` : "", v.campagne || "", hostVanUrl(v.verwijzer) || ""].filter(Boolean).map(esc).join(" · ");
      return `<tr data-id="${esc(v.id)}">
        <td><button class="bezoeker-knop" type="button" data-open="${esc(v.id)}" title="Volledige ID: ${esc(v.id)}">${verkortId(v.id)}</button>
          <div class="cel-sub"><span class="badge ${v.terugkerend ? "terug" : "nieuw"}">${v.terugkerend ? "Terugkerend" : "Nieuw"}</span>${v.sessies_totaal > v.sessies ? ` <span class="badge">${v.sessies_totaal}× totaal</span>` : ""}</div>
        </td>
        <td><span class="cel-sterk">${locatie}</span><div class="cel-sub">${landRegel || "Locatie onbekend"}</div></td>
        <td><span class="cel-sterk">${netwerk}</span><div class="cel-sub">${netwerkSub || (v.asn ? esc(v.asn) : "Geen ASN")}</div></td>
        <td><span class="badge type">${esc(apparaatNaam(v.toestel_type))}</span> <span class="cel-sterk">${esc(browser)}</span><div class="cel-sub">${esc([os, v.toestel].filter(Boolean).join(" · "))}</div></td>
        <td><span class="cel-sterk">${esc(bron)}</span><div class="cel-sub">${bronSub || "&nbsp;"}</div></td>
        <td title="${esc(fmtVolledig(v.laatste_in_periode))}"><span class="cel-sterk">${esc(fmtRelatief(v.laatste_in_periode))}</span><div class="cel-sub">${esc(fmtDatumTijd(v.laatste_in_periode))}</div></td>
        <td class="getal">${getal(v.sessies)}</td>
        <td class="getal">${getal(v.weergaven)}</td>
        <td class="getal">${v.klikken ? getal(v.klikken) : "–"}</td>
      </tr>`;
    })
    .join("");

  const leeg = $("wie-leeg");
  leeg.hidden = zichtbaar.length > 0;
  leeg.textContent = wie.length ? "Geen bezoekers die aan je zoekopdracht voldoen." : "Nog geen bezoekers geregistreerd in deze periode.";
  // Opnieuw koppelen is niet nodig: één gedelegeerde listener op document vangt alle klikken af.
}

// ───────────────────────── recent, pagina's, bronnen, apparaten, klikken ─────────────────────────

function renderRecent() {
  const recent = data.wanneer.recent || [];
  const el = $("recent");
  if (!recent.length) {
    el.innerHTML = `<li class="leeg">Nog geen activiteit in deze periode.</li>`;
    return;
  }
  el.innerHTML = recent
    .map((r) => {
      const plek = [r.stad, landNaam(r.land_code, "")].filter(Boolean).join(", ") || "Locatie onbekend";
      const netwerk = r.organisatie || "";
      const bron = r.bron || "";
      return `<li>
        <span class="tijd" title="${esc(fmtVolledig(r.tijd))}">${esc(fmtTijd(r.tijd))}</span>
        <div class="wat">
          ${padLink(r.pad)}
          <div class="meta-regel"><button class="linkknop" type="button" data-open="${esc(r.bezoeker)}" title="${esc(r.bezoeker)}">${verkortId(r.bezoeker)}</button> · ${esc(plek)}${netwerk ? ` · ${esc(netwerk)}` : ""}${bron ? ` · via ${esc(bron)}` : ""} · ${esc(apparaatNaam(r.toestel_type))}</div>
        </div>
      </li>`;
    })
    .join("");
}

function renderPaginas() {
  const paginas = data.wat.paginas || [];
  $("paginas-body").innerHTML = paginas.length
    ? paginas
        .map(
          (p) => `<tr>
            <td>${padLink(p.pad)}<div class="cel-sub">${esc(p.titel || "")}</div></td>
            <td class="getal">${getal(p.weergaven)}</td>
            <td class="getal">${getal(p.bezoekers)}</td>
            <td class="getal">${esc(fmtDuur(p.gem_duur_ms))}</td>
            <td class="getal">${Math.round(p.scroll_gem || 0)}%<span class="scrollbalk"><span style="width:${Math.max(0, Math.min(100, p.scroll_gem || 0))}%"></span></span></td>
          </tr>`,
        )
        .join("")
    : `<tr><td colspan="5" class="leeg">Nog geen paginaweergaven in deze periode.</td></tr>`;

  const mapper = (item) => ({
    naam: padLink(item.pad),
    aantal: getal(item.sessies),
    eenheid: "sessies",
    waarde: item.sessies,
  });
  renderLijst("instappaginas", data.wat.instappaginas, mapper, "Nog geen instappagina's.");
  renderLijst("uitstappaginas", data.wat.uitstappaginas, mapper, "Nog geen uitstappagina's.");
}

function renderBronnen() {
  const w = data.wat;
  renderLijst("bronnen", w.bronnen, (b) => ({
    naam: esc(b.naam),
    sub: `· ${getal(b.bezoekers)} bezoekers`,
    aantal: getal(b.sessies),
    eenheid: "sessies",
    waarde: b.sessies,
  }), "Nog geen bronnen bekend.");
  renderLijst("verwijzers", w.verwijzers, (v) => ({
    naam: esc(v.host),
    sub: `· ${getal(v.bezoekers)} bezoekers`,
    aantal: getal(v.sessies),
    eenheid: "sessies",
    waarde: v.sessies,
  }), "Geen externe verwijzende sites.");
  renderLijst("campagnes", w.campagnes, (c) => ({
    naam: esc(c.campagne),
    sub: `· ${getal(c.bezoekers)} bezoekers`,
    aantal: getal(c.sessies),
    eenheid: "sessies",
    waarde: c.sessies,
  }), "Geen UTM-campagnes geregistreerd.");
}

function renderApparaten() {
  const w = data.wat;
  const mapper = (item) => ({
    naam: esc(item.naam),
    aantal: getal(item.sessies),
    eenheid: "sessies",
    waarde: item.sessies,
  });
  renderLijst("apparaten", w.apparaten, (item) => mapper({ ...item, naam: apparaatNaam(item.naam) }), "Nog geen gegevens.");
  renderLijst("browsers", w.browsers, mapper, "Nog geen gegevens.");
  renderLijst("systemen", w.systemen, mapper, "Nog geen gegevens.");
  renderLijst("talen", w.talen, mapper, "Nog geen gegevens.");
}

function doelInfo(doel) {
  if (String(doel).startsWith("mailto:")) {
    return { label: "E-mail", sub: doel.replace(/^mailto:/, ""), href: doel };
  }
  const url = veiligeUrl(doel);
  const host = hostVanUrl(doel);
  const bekend = {
    "linkedin.com": "LinkedIn",
    "github.com": "GitHub",
    "x.com": "X / Twitter",
    "twitter.com": "Twitter",
    "facebook.com": "Facebook",
    "instagram.com": "Instagram",
    "youtube.com": "YouTube",
    "hendriks.pm": "hendriks.pm",
  };
  const label = bekend[host] || host || "Externe link";
  let sub = host;
  try {
    const u = new URL(doel);
    const pad = `${u.pathname}${u.search}`;
    sub = `${host}${pad.length > 46 ? `${pad.slice(0, 46)}…` : pad}`;
  } catch { /* laat host staan */ }
  return { label, sub, href: url };
}

function doelHtml(doel) {
  const info = doelInfo(doel);
  const naam = info.href
    ? `<a href="${esc(info.href)}" target="_blank" rel="noopener noreferrer">${esc(info.label)}</a>`
    : esc(info.label);
  return `${naam}<span class="sub-naam">${esc(info.sub)}</span>`;
}

function renderKlikken() {
  const klikken = data.wat.klikken || [];
  renderLijst("klikken", klikken, (k) => ({
    naam: `${doelHtml(k.doel)} <span class="badge">${esc(soortNaam(k.soort))}</span>`,
    sub: `· ${getal(k.bezoekers)} bezoekers`,
    aantal: getal(k.aantal),
    eenheid: "kliks",
    waarde: k.aantal,
  }), "Nog geen doorkliks geregistreerd.");
}

// ───────────────────────── detail-lade ─────────────────────────

async function openDetail(id) {
  const token = ++detailToken;
  vorigeFocus = document.activeElement;
  $("lade").hidden = false;
  $("overlay").hidden = false;
  $("lade").setAttribute("aria-hidden", "false");
  document.body.style.overflow = "hidden";
  $("lade-titel").textContent = `Bezoeker ${verkortId(id)}`;
  $("lade-inhoud").innerHTML = `<p class="leeg">Tijdlijn laden…</p>`;
  $("lade-sluit").focus();
  try {
    const antwoord = await fetch(`/api/analyse/bezoeker?id=${encodeURIComponent(id)}`, {
      credentials: "same-origin",
      headers: { Accept: "application/json" },
      cache: "no-store",
    });
    if (antwoord.status === 401) {
      sluitDetail();
      window.location.replace("/inzicht/");
      return;
    }
    if (!antwoord.ok) throw new Error(antwoord.status === 404 ? "Bezoeker niet gevonden." : `Server gaf status ${antwoord.status}.`);
    const detail = await antwoord.json();
    if (token !== detailToken) return;
    renderDetail(detail);
  } catch (e) {
    if (token !== detailToken) return;
    $("lade-inhoud").innerHTML = `<p class="leeg">${esc(e.message || "Kon bezoeker niet laden.")}</p>`;
  }
}

function sluitDetail() {
  detailToken++;
  $("lade").hidden = true;
  $("overlay").hidden = true;
  $("lade").setAttribute("aria-hidden", "true");
  document.body.style.overflow = "";
  if (vorigeFocus && typeof vorigeFocus.focus === "function") vorigeFocus.focus();
  vorigeFocus = null;
}

function renderDetail(detail) {
  const b = detail.bezoeker;
  const sessies = detail.sessies || [];
  $("lade-titel").textContent = `Bezoeker ${verkortId(b.id)}`;
  const locatie = [
    b.stad ? `${vlag(b.land_code)} ${esc(b.stad)}` : "",
    [b.regio, landNaam(b.land_code, b.land)].filter(Boolean).map(esc).join(", "),
  ].filter(Boolean).join("<br>") || "Onbekend";
  const apparaat = [
    `<span class="badge type">${esc(apparaatNaam(b.toestel_type))}</span> ${esc(b.toestel || "Onbekend")}`,
    `${esc(b.browser || "Onbekend")} ${esc(b.browser_versie || "")}`.trim(),
    `${esc(b.os || "Onbekend")} ${esc(b.os_versie || "")}`.trim(),
    [b.scherm, b.taal].filter(Boolean).map(esc).join(" · "),
  ].filter(Boolean).join("<br>");
  const verwijzerHtml = b.verwijzer
    ? (() => {
        const href = veiligeUrl(b.verwijzer);
        return href ? `<a href="${esc(href)}" target="_blank" rel="noopener noreferrer">${esc(hostVanUrl(b.verwijzer) || b.verwijzer)}</a>` : esc(b.verwijzer);
      })()
    : "Geen (direct)";
  const campagneHtml = b.campagne ? esc(b.campagne) : "–";

  let html = `<div class="detail-blok">
    <h3>Profiel</h3>
    <dl class="detail-grid">
      <dt>Bezoeker</dt><dd><code>${esc(b.id)}</code> <span class="badge ${b.sessies_totaal > 1 ? "terug" : "nieuw"}">${b.sessies_totaal > 1 ? "Terugkerend" : "Nieuw"}</span></dd>
      <dt>Eerste bezoek</dt><dd>${esc(fmtVolledig(b.eerste_keer))}</dd>
      <dt>Laatste bezoek</dt><dd>${esc(fmtVolledig(b.laatste_keer))} <span class="cel-sub">(${esc(fmtRelatief(b.laatste_keer))})</span></dd>
      <dt>Totaal</dt><dd>${getal(b.sessies_totaal)} sessies · ${getal(b.paginaweergaven_totaal)} weergaven · ${getal(b.klikken_totaal)} kliks</dd>
    </dl>
  </div>
  <div class="detail-blok">
    <h3>Waar &amp; netwerk</h3>
    <dl class="detail-grid">
      <dt>Locatie</dt><dd>${locatie}${b.tijdzone ? `<br><span class="cel-sub">${esc(b.tijdzone)}</span>` : ""}</dd>
      <dt>Netwerk</dt><dd>${esc(b.organisatie || "Onbekend netwerk")}${b.asn ? `<br><span class="cel-sub">${esc(b.asn)}</span>` : ""}</dd>
      <dt>IP-versie</dt><dd>${b.ip_versie === 4 ? "IPv4" : b.ip_versie === 6 ? "IPv6" : "Onbekend"} <span class="cel-sub">(IP niet opgeslagen)</span></dd>
      <dt>Herkomst</dt><dd>${esc(b.bron || "Onbekend")}<br><span class="cel-sub">Verwijzer: ${verwijzerHtml}</span><br><span class="cel-sub">Campagne: ${campagneHtml}</span></dd>
    </dl>
  </div>
  <div class="detail-blok">
    <h3>Apparaat</h3>
    <dl class="detail-grid"><dt>Apparaat</dt><dd>${apparaat}</dd></dl>
  </div>
  <div class="detail-blok">
    <h3>Sessies (${sessies.length}${b.sessies_totaal > sessies.length ? ` van ${b.sessies_totaal}` : ""})</h3>
    ${sessies.length ? "" : `<p class="leeg">Nog geen sessies.</p>`}
  </div>`;

  html += sessies
    .map((s) => {
      const weergaven = (s.weergaven || [])
        .map(
          (w) => `<div class="sessie-weergave">
            <span class="tijd" title="${esc(fmtVolledig(w.tijd))}">${esc(fmtTijd(w.tijd))}</span>
            <div>${padLink(w.pad)}<div class="cel-sub">${esc(w.titel || "")}${w.verwijzer ? ` · vanaf ${esc(hostVanUrl(w.verwijzer) || w.verwijzer)}` : ""}</div></div>
            <span class="duur">${esc(fmtDuur(w.duur_ms))} · ${Math.round(w.scroll_pct || 0)}%</span>
          </div>`,
        )
        .join("");
      const klikken = (s.klikken || [])
        .map((k) => `<div class="sessie-klik"><strong>Klik</strong> ${doelHtml(k.doel)} <span class="badge">${esc(soortNaam(k.soort))}</span> · ${esc(fmtTijd(k.tijd))}</div>`)
        .join("");
      return `<div class="sessie">
        <div class="sessie-kop">
          <strong>${esc(fmtVolledig(s.start))}</strong>
          <span>${esc(fmtDuur(s.duur_ms))} · ${getal(s.paginaweergaven)} pag.${s.bron ? ` · ${esc(s.bron)}` : ""}</span>
        </div>
        ${weergaven || `<p class="leeg">Geen paginaweergaven.</p>`}
        ${klikken}
      </div>`;
    })
    .join("");

  $("lade-inhoud").innerHTML = html;
}

// ───────────────────────── bediening ─────────────────────────

document.addEventListener("click", (e) => {
  const openKnop = e.target.closest?.("[data-open]");
  if (openKnop) {
    e.preventDefault();
    openDetail(openKnop.dataset.open);
    return;
  }
  if (e.target.closest?.("#lade-sluit") || e.target.id === "overlay") {
    sluitDetail();
    return;
  }
  const rij = e.target.closest?.("#wie-body tr[data-id]");
  if (rij) openDetail(rij.dataset.id);
});

document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !$("lade").hidden) sluitDetail();
});

document.querySelector(".periodes").addEventListener("click", (e) => {
  const knop = e.target.closest("button[data-dagen]");
  if (!knop) return;
  huidigeDagen = Number(knop.dataset.dagen);
  document.querySelectorAll(".periodes button").forEach((b) => b.setAttribute("aria-pressed", String(b === knop)));
  $("export").href = `/api/analyse/export.csv?dagen=${huidigeDagen}`;
  laad();
});

$("vernieuw").addEventListener("click", () => laad());
$("zoek").addEventListener("input", () => renderWie());
$("uitloggen")?.addEventListener("click", async () => {
  const knop = $("uitloggen");
  knop.disabled = true;
  try {
    await fetch("/api/analyse/uitloggen", { method: "POST", credentials: "same-origin" });
  } catch { /* gewoon naar de loginpagina */ }
  window.location.replace("/inzicht/");
});

laad();
setInterval(() => {
  if (!document.hidden) laad();
}, 60_000);
