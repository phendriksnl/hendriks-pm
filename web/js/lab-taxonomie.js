// Lab: taxonomie als radiale boom (iTOL-stijl). Klik een tak om in te zoomen, het midden om terug te gaan.
// Layout: bladeren krijgen gelijke hoekvakjes, een interne knoop zit midden boven zijn kinderen, de straal volgt de
// diepte. Takken zijn haaks: eerst een boog op de straal van de ouder, dan een rechte lijn naar buiten.
import BOOM from "./taxonomie-data.js";

const $ = (id) => document.getElementById(id);
const svg = $("tax-svg");
if (svg) start();

function start() {
  const NS = "http://www.w3.org/2000/svg";
  const C = 500, R0 = 46, GAT = 0.32; // middelpunt, buitenstraal knopen, straal 1e ring, wig bovenaan (rad)
  const STATUS = {
    klaar: ["werkt", "#5ad17a"], test: ["in test", "#4fd6c8"], bezig: ["bezig", "#ffb547"],
    volgende: ["volgende", "#ff8a3d"], onderzoek: ["onderzoek", "#c792ea"], idee: ["idee", "#8b98a7"],
    geparkeerd: ["geparkeerd", "#566271"],
  };
  const PALET = ["#4fd6c8", "#ffb547", "#8fd8ff", "#ff7a90", "#a6e36b", "#c792ea", "#ffd166", "#6ea8ff",
    "#ff9f5a", "#7ee0b5", "#f28dd0", "#b8c4d0"];
  const ui = { zoek: $("tax-zoek"), kleur: $("tax-kleur"), relaties: $("tax-relaties"), terug: $("tax-terug"),
    pad: $("tax-pad"), info: $("tax-info"), legenda: $("tax-legenda"), stats: $("tax-stats") };

  // ───── boom voorbereiden ─────
  const knopen = new Map();
  (function loop(k, ouder, diepte) {
    k.ouder = ouder; k.diepte = diepte; k.k = k.k || [];
    knopen.set(k.id, k);
    k.k.forEach((c) => loop(c, k, diepte + 1));
  })(BOOM, null, 0);
  const maaktMogelijk = new Map();
  for (const k of knopen.values()) for (const v of k.v || []) {
    if (!maaktMogelijk.has(v)) maaktMogelijk.set(v, []);
    maaktMogelijk.get(v).push(k.id);
  }
  const bladeren = (k) => (k.k.length ? k.k.flatMap(bladeren) : [k]);
  const pad = (k) => { const p = []; for (let x = k; x; x = x.ouder) p.unshift(x); return p; };
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  const kort = (s, n) => (s.length > n ? s.slice(0, n - 1).trimEnd() + "…" : s);

  // ───── layout ─────
  function layout(wortel) {
    const bl = bladeren(wortel), n = bl.length;
    const vak = (2 * Math.PI - (n > 1 ? GAT : 0)) / Math.max(n, 1);
    const maxD = Math.max(...bl.map((b) => b.diepte - wortel.diepte), 1);
    // weinig bladeren: kleinere cirkel en meer ruimte voor labels
    const R = n <= 12 ? 215 : n <= 40 ? 255 : 300;
    const straal = (d) => (d === 0 ? 0 : maxD === 1 ? R : R0 + ((d - 1) * (R - R0)) / (maxD - 1));
    const pos = new Map();
    let i = 0;
    (function zet(k) {
      const d = k.diepte - wortel.diepte;
      let a;
      if (!k.k.length) a = (n > 1 ? GAT / 2 : 0) + (i++ + 0.5) * vak;
      else { k.k.forEach(zet); a = (pos.get(k.k[0].id).a + pos.get(k.k[k.k.length - 1].id).a) / 2; }
      pos.set(k.id, { a, r: straal(d), d });
    })(wortel);
    return { wortel, pos, vak, n, R };
  }
  const xy = (r, a) => [C + r * Math.sin(a), C - r * Math.cos(a)];
  const f = (v) => v.toFixed(1);

  // ───── toestand ─────
  let huidig = layout(BOOM), getoond = huidig.pos, gekozen = null, treffers = null, anim = null;

  function kleurVan(id, lay) {
    const k = knopen.get(id);
    if (ui.kleur.value === "status") return STATUS[k.s]?.[1] || "#8b98a7";
    const p = pad(k), top = p[lay.wortel.diepte + 1];
    if (!top) return "#d9e0e8";
    return PALET[lay.wortel.k.indexOf(top) % PALET.length];
  }

  function teken(pos, lay) {
    const w = lay.wortel, bl = bladeren(w), R = lay.R, fs = Math.max(8.5, Math.min(15, lay.vak * (R + 20) * 0.72));
    const tekens = Math.round((C - R - 30) / (fs * 0.52));
    let s = "";
    // gekleurde band per tak van de huidige wortel
    for (const top of w.k) {
      const b = bladeren(top).map((x) => pos.get(x.id)).filter(Boolean);
      if (!b.length) continue;
      const a0 = Math.min(...b.map((p) => p.a)) - lay.vak / 2 + 0.004, a1 = Math.max(...b.map((p) => p.a)) + lay.vak / 2 - 0.004;
      const groot = a1 - a0 > Math.PI ? 1 : 0, r1 = R + 6, r2 = R + 13;
      const [x1, y1] = xy(r1, a0), [x2, y2] = xy(r1, a1), [x3, y3] = xy(r2, a1), [x4, y4] = xy(r2, a0);
      s += `<path class="tax-band" data-id="${top.id}" fill="${kleurVan(bladeren(top)[0].id, lay)}" d="M${f(x1)} ${f(y1)}A${r1} ${r1} 0 ${groot} 1 ${f(x2)} ${f(y2)}L${f(x3)} ${f(y3)}A${r2} ${r2} 0 ${groot} 0 ${f(x4)} ${f(y4)}Z"><title>${esc(top.t)}: klik om in te zoomen</title></path>`;
    }
    // uitlijnlijntjes van blad naar de band
    for (const b of bl) {
      const p = pos.get(b.id); if (!p || p.r >= R - 1) continue;
      const [x1, y1] = xy(p.r + 4, p.a), [x2, y2] = xy(R + 4, p.a);
      s += `<line class="tax-gids" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}"/>`;
    }
    // haakse takken
    for (const [id, p] of pos) {
      const k = knopen.get(id); if (k === w || !k.ouder) continue;
      const q = pos.get(k.ouder.id); if (!q) continue;
      const [x0, y0] = xy(q.r, q.a), [x1, y1] = xy(q.r, p.a), [x2, y2] = xy(p.r, p.a);
      const sweep = p.a > q.a ? 1 : 0, groot = Math.abs(p.a - q.a) > Math.PI ? 1 : 0;
      const boog = q.r > 0.5 ? `A${f(q.r)} ${f(q.r)} 0 ${groot} ${sweep} ${f(x1)} ${f(y1)}` : `L${f(x1)} ${f(y1)}`;
      const dik = k.s === "klaar" ? 2.4 : k.s === "test" || k.s === "bezig" ? 1.6 : 1.1;
      const stip = k.s === "idee" || k.s === "onderzoek" || k.s === "geparkeerd" ? ' stroke-dasharray="3 3"' : "";
      s += `<path class="tax-tak${dim(id)}" stroke="${kleurVan(id, lay)}" stroke-width="${dik}"${stip} d="M${f(x0)} ${f(y0)}${boog}L${f(x2)} ${f(y2)}"/>`;
    }
    // verbanden (vereist): bogen door het midden
    const toonAlle = ui.relaties.checked;
    for (const [id] of pos) {
      for (const v of knopen.get(id).v || []) {
        if (!pos.has(v) || !(toonAlle || id === gekozen || v === gekozen)) continue;
        const p = pos.get(id), q = pos.get(v), [x1, y1] = xy(p.r, p.a), [x2, y2] = xy(q.r, q.a);
        const am = (p.a + q.a) / 2, [cx, cy] = xy(Math.min(p.r, q.r) * 0.25, am);
        s += `<path class="tax-rel${id === gekozen || v === gekozen ? " aan" : ""}" d="M${f(x1)} ${f(y1)}Q${f(cx)} ${f(cy)} ${f(x2)} ${f(y2)}"/>`;
      }
    }
    // knopen en labels
    for (const [id, p] of pos) {
      const k = knopen.get(id); if (k === w) continue;
      const [x, y] = xy(p.r, p.a), kleur = STATUS[k.s]?.[1] || "#8b98a7", intern = k.k.length > 0;
      s += `<circle class="tax-knoop${intern ? " intern" : ""}${id === gekozen ? " gekozen" : ""}${dim(id)}" data-id="${id}" cx="${f(x)}" cy="${f(y)}" r="${intern ? 4.2 : 3.2}" fill="${kleur}" tabindex="-1"><title>${esc(k.t)}</title></circle>`;
      if (!intern) {
        const [lx, ly] = xy(R + 18, p.a), links = p.a > Math.PI, rot = (p.a * 180) / Math.PI - 90 + (links ? 180 : 0);
        s += `<text class="tax-label${id === gekozen ? " gekozen" : ""}${treffers?.has(id) ? " treffer" : ""}${dim(id)}" data-id="${id}" x="${f(lx)}" y="${f(ly)}" font-size="${f(fs)}" text-anchor="${links ? "end" : "start"}" dominant-baseline="middle" transform="rotate(${f(rot)} ${f(lx)} ${f(ly)})">${esc(kort(k.t, tekens))}</text>`;
      }
    }
    // midden: wortel, klik = terug
    s += `<g class="tax-midden" data-terug="1"><circle cx="${C}" cy="${C}" r="${R0 - 12}"/>` +
      `<text x="${C}" y="${C - 4}" text-anchor="middle" font-size="13">${esc(kort(w.t, 16))}</text>` +
      `<text x="${C}" y="${C + 13}" text-anchor="middle" font-size="10" class="zacht">${w.ouder ? "↑ terug" : bl.length + " bladeren"}</text></g>`;
    svg.innerHTML = s;
  }
  const dim = (id) => (treffers && !treffers.has(id) ? " dim" : "");

  // ───── zoomen met animatie ─────
  function zoom(k) {
    if (!k.k.length) return;
    const nieuw = layout(k), oud = getoond, duur = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 520;
    const t0 = performance.now();
    cancelAnimationFrame(anim);
    const stap = (nu) => {
      const t = duur ? Math.min(1, (nu - t0) / duur) : 1, e = t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
      const tussen = new Map();
      for (const [id, p] of nieuw.pos) {
        const knoop = knopen.get(id);
        const van = oud.get(id) || oud.get(knoop.ouder?.id) || { a: p.a, r: 0 };
        tussen.set(id, { a: van.a + (p.a - van.a) * e, r: van.r + (p.r - van.r) * e, d: p.d });
      }
      teken(tussen, nieuw);
      getoond = tussen;
      if (t < 1) anim = requestAnimationFrame(stap);
      else { getoond = nieuw.pos; teken(nieuw.pos, nieuw); }
    };
    huidig = nieuw;
    anim = requestAnimationFrame(stap);
    werkPad(); werkLegenda(); werkStats();
  }

  // ───── panelen ─────
  function werkPad() {
    ui.pad.innerHTML = pad(huidig.wortel).map((k, i, a) => (i === a.length - 1
      ? `<strong>${esc(k.t)}</strong>` : `<button type="button" class="tax-kruimel" data-id="${k.id}">${esc(k.t)}</button>`)).join(" › ");
    ui.terug.disabled = !huidig.wortel.ouder;
  }
  function werkLegenda() {
    const w = huidig.wortel;
    ui.legenda.innerHTML = w.k.map((c) => {
      const n = bladeren(c).length, kleur = kleurVan(bladeren(c)[0].id, huidig);
      return `<li><button type="button" data-id="${c.id}" ${c.k.length ? "" : 'data-blad="1"'} style="--k:${kleur}"><span class="tax-vlak"></span>${esc(c.t)} <span class="meta">${c.k.length ? n : STATUS[c.s]?.[0] || c.s}</span></button></li>`;
    }).join("");
  }
  function werkStats() {
    const tel = {};
    for (const id of huidig.pos.keys()) { const s = knopen.get(id).s; tel[s] = (tel[s] || 0) + 1; }
    ui.stats.innerHTML = `<span><strong>${huidig.pos.size - 1}</strong> knopen</span>` + Object.entries(STATUS)
      .filter(([s]) => tel[s]).map(([s, [n, k]]) => `<span><i style="background:${k}"></i>${n} <strong>${tel[s]}</strong></span>`).join("");
  }
  function kies(id) {
    gekozen = id;
    const k = knopen.get(id), [sn, sk] = STATUS[k.s] || [k.s, "#8b98a7"];
    const lijst = (ids) => ids.map((v) => `<button type="button" class="tax-link" data-ga="${v}">${esc(knopen.get(v).t)}</button>`).join(" ");
    const mm = maaktMogelijk.get(id) || [];
    ui.info.innerHTML = `<p class="meta">${pad(k).slice(1, -1).map((x) => esc(x.t)).join(" › ") || "&nbsp;"}</p>` +
      `<h3>${esc(k.t)} <span class="tax-status" style="--k:${sk}">${sn}</span>${k.keuze ? ' <span class="tax-status" style="--k:#ffd166">keuzepunt</span>' : ""}</h3>` +
      (k.x ? `<p>${esc(k.x)}</p>` : "") +
      (k.d ? `<p class="tax-docs">Lees meer: ${k.d.map(([t, u]) => `<a href="${esc(u)}" target="_blank" rel="noopener">${esc(t)} ↗</a>`).join(" · ")}</p>` : "") +
      (k.k.length ? `<p class="meta">${k.k.length} subtakken · ${bladeren(k).length} bladeren · <button type="button" class="tax-link" data-zoom="${id}">zoom in →</button></p>` : "") +
      (k.v?.length ? `<p><span class="meta">vereist</span> ${lijst(k.v)}</p>` : "") +
      (mm.length ? `<p><span class="meta">maakt mogelijk</span> ${lijst(mm)}</p>` : "");
    teken(getoond, huidig);
  }
  function ga(id) { // spring naar een knoop: zoom naar zijn tak en selecteer hem
    const k = knopen.get(id);
    if (!huidig.pos.has(id)) zoom(k.k.length ? k : k.ouder || BOOM);
    kies(id);
  }

  // ───── interactie ─────
  svg.addEventListener("click", (e) => {
    if (e.target.closest("[data-terug]")) { if (huidig.wortel.ouder) zoom(huidig.wortel.ouder); return; }
    const id = e.target.closest("[data-id]")?.dataset.id; if (!id) return;
    const k = knopen.get(id);
    if (k.k.length && k !== huidig.wortel) { zoom(k); kies(id); } else kies(id);
  });
  svg.addEventListener("mouseover", (e) => {
    const id = e.target.closest(".tax-label,.tax-knoop")?.dataset.id;
    if (id) svg.setAttribute("aria-description", knopen.get(id).t);
  });
  document.addEventListener("click", (e) => {
    const b = e.target.closest("[data-ga],[data-zoom],.tax-kruimel,#tax-legenda button"); if (!b) return;
    if (b.dataset.ga) ga(b.dataset.ga);
    else if (b.dataset.zoom) zoom(knopen.get(b.dataset.zoom));
    else if (b.classList.contains("tax-kruimel")) zoom(knopen.get(b.dataset.id));
    else if (b.dataset.blad) kies(b.dataset.id);
    else { zoom(knopen.get(b.dataset.id)); kies(b.dataset.id); }
  });
  ui.terug.addEventListener("click", () => huidig.wortel.ouder && zoom(huidig.wortel.ouder));
  ui.kleur.addEventListener("change", () => { teken(getoond, huidig); werkLegenda(); });
  ui.relaties.addEventListener("change", () => teken(getoond, huidig));
  ui.zoek.addEventListener("input", () => {
    const w = ui.zoek.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
    treffers = w.length ? new Set([...knopen.values()].filter((k) => w.every((t) => (k.t + " " + (k.x || "")).toLowerCase().includes(t))).map((k) => k.id)) : null;
    if (treffers) for (const id of [...treffers]) for (let x = knopen.get(id).ouder; x; x = x.ouder) treffers.add(x.id);
    const echt = treffers ? [...treffers].filter((id) => (knopen.get(id).t + " " + (knopen.get(id).x || "")).toLowerCase().includes(w[0])).length : 0;
    ui.zoek.setAttribute("aria-description", treffers ? `${echt} treffers` : "");
    teken(getoond, huidig);
  });
  ui.zoek.addEventListener("keydown", (e) => {
    if (e.key !== "Enter" || !treffers) return;
    e.preventDefault();
    const w = ui.zoek.value.trim().toLowerCase();
    const eerste = [...knopen.values()].find((k) => k !== BOOM && (k.t + " " + (k.x || "")).toLowerCase().includes(w.split(/\s+/)[0]) && !k.k.length)
      || [...knopen.values()].find((k) => k !== BOOM && treffers.has(k.id));
    if (eerste) ga(eerste.id);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && huidig.wortel.ouder && !e.target.closest("input")) zoom(huidig.wortel.ouder);
  });

  $("tax-paneel").hidden = false;
  teken(huidig.pos, huidig); werkPad(); werkLegenda(); werkStats();
  kies(BOOM.k[0].id);
}
