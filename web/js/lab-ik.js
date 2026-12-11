// Lab: inverse kinematica met CCD en FABRIK. Beide oplossers zijn generators die na elke deelstap
// hun tussenstand teruggeven; de live-modus draait ze door tot ze klaar zijn, de stapmodus één yield per klik.

const $ = (id) => document.getElementById(id);
const doek = $("ik-doek");
const ctx = doek.getContext("2d");
const B = 720, H = 440; // logische maat van het canvas
const TOL = 0.5; // klaar als de punt binnen een halve pixel van het doel zit
const KLEUR = { ccd: "#ffb547", fabrik: "#4fd6c8" };
const NAAM = { ccd: "CCD", fabrik: "FABRIK" };

const ui = {
  algo: $("ik-algo"), segmenten: $("ik-segmenten"), segUit: $("ik-segmenten-uit"),
  iter: $("ik-iter"), iterUit: $("ik-iter-uit"), stapmodus: $("ik-stapmodus"),
  stap: $("ik-stap"), ronde: $("ik-ronde"), reset: $("ik-reset"), stats: $("ik-stats"), uitleg: $("ik-uitleg"),
};

// ───── vectoren ─────
const sub = (a, b) => ({ x: a.x - b.x, y: a.y - b.y });
const add = (a, b) => ({ x: a.x + b.x, y: a.y + b.y });
const mul = (a, s) => ({ x: a.x * s, y: a.y * s });
const len = (a) => Math.hypot(a.x, a.y);
const dist = (a, b) => len(sub(a, b));
const norm = (a) => { const l = len(a) || 1; return { x: a.x / l, y: a.y / l }; };
const draai = (p, om, hoek) => {
  const c = Math.cos(hoek), s = Math.sin(hoek), d = sub(p, om);
  return { x: om.x + d.x * c - d.y * s, y: om.y + d.x * s + d.y * c };
};
const graden = (r) => (r * 180 / Math.PI).toFixed(1).replace(".", ",") + "°";

// ───── toestand ─────
const basis = { x: B / 2, y: H - 40 };
let doel = { x: B / 2 + 170, y: H - 250 };
let lengtes = [];
const arm = { ccd: [], fabrik: [] }; // punten p0..pn
const stand = { ccd: null, fabrik: null }; // laatste info per oplosser
const gen = { ccd: null, fabrik: null }; // lopende generator in stapmodus
let markering = { ccd: null, fabrik: null }; // wat de laatste deelstap tekent

function maakArm() {
  const n = +ui.segmenten.value;
  const totaal = 300;
  // aflopende lengtes, zoals bij een echte robotarm (schouder, elleboog, pols, …)
  const w = Array.from({ length: n }, (_, i) => n - i * 0.45);
  const som = w.reduce((a, b) => a + b, 0);
  lengtes = w.map((x) => (x / som) * totaal);
  for (const k of ["ccd", "fabrik"]) {
    const p = [{ ...basis }];
    // licht gebogen startpose, zodat CCD niet in een gestrekte singuliere stand begint
    let hoek = -Math.PI / 2;
    for (const L of lengtes) { hoek += 0.25; p.push(add(p[p.length - 1], { x: Math.cos(hoek) * L, y: Math.sin(hoek) * L })); }
    arm[k] = p;
    gen[k] = null;
    markering[k] = null;
    stand[k] = { iteraties: 0, fout: dist(p[p.length - 1], doel), klaar: false };
  }
}

// ───── CCD ─────
// Per iteratie: van het laatste gewricht naar de basis. Draai elk gewricht zo dat de lijn gewricht→punt
// door het doel gaat. Alles voorbij dat gewricht draait mee.
function* ccd(p, t, maxIter) {
  const n = p.length - 1;
  const buiten = dist(p[0], t) > lengtes.reduce((a, b) => a + b, 0);
  for (let it = 1; it <= maxIter; it++) {
    for (let i = n - 1; i >= 0; i--) {
      const e = p[n];
      const a = sub(e, p[i]), b = sub(t, p[i]);
      const hoek = Math.atan2(a.x * b.y - a.y * b.x, a.x * b.x + a.y * b.y);
      for (let j = i + 1; j <= n; j++) p[j] = draai(p[j], p[i], hoek);
      yield {
        iteraties: it, fout: dist(p[n], t), klaar: false,
        mark: { gewricht: i, van: e, naar: p[n] },
        tekst: `Iteratie ${it}, gewricht ${i}: draai ${graden(hoek)} zodat de lijn gewricht → punt door het doel gaat.`,
      };
      if (dist(p[n], t) < TOL) return { iteraties: it, fout: dist(p[n], t), klaar: true, tekst: `Klaar na ${it} iteratie(s).` };
    }
  }
  if (buiten) return { iteraties: maxIter, fout: dist(p[n], t), klaar: true, buiten: true, tekst: `Doel buiten bereik: na ${maxIter} iteraties wijst de arm zo goed mogelijk naar het doel.` };
  return { iteraties: maxIter, fout: dist(p[n], t), klaar: false, tekst: `Gestopt na ${maxIter} iteraties (maximum).` };
}

// ───── FABRIK ─────
// Achterwaarts: zet de punt op het doel en trek de keten erachteraan, elk segment weer op zijn lengte.
// Voorwaarts: zet de basis terug en trek de keten de andere kant op. Geen hoeken nodig, alleen punten.
function* fabrik(p, t, maxIter, L) {
  const n = p.length - 1;
  const bereik = L.reduce((a, b) => a + b, 0);
  if (dist(p[0], t) > bereik) {
    const r = norm(sub(t, p[0]));
    for (let i = 1; i <= n; i++) p[i] = add(p[i - 1], mul(r, L[i - 1]));
    yield { iteraties: 1, fout: dist(p[n], t), klaar: false, mark: { gestrekt: true }, tekst: "Doel buiten bereik: de arm strekt zich in één keer naar het doel." };
    return { iteraties: 1, fout: dist(p[n], t), klaar: true, buiten: true, tekst: "Doel buiten bereik: dichterbij kan niet." };
  }
  const p0 = { ...p[0] };
  for (let it = 1; it <= maxIter; it++) {
    p[n] = { ...t };
    yield { iteraties: it, fout: 0, klaar: false, mark: { punt: n, fase: "terug" }, tekst: `Iteratie ${it}, achterwaarts: zet de punt (p${n}) op het doel.` };
    for (let i = n - 1; i >= 0; i--) {
      p[i] = add(p[i + 1], mul(norm(sub(p[i], p[i + 1])), L[i]));
      yield { iteraties: it, fout: dist(p[0], p0), klaar: false, mark: { punt: i, anker: i + 1, fase: "terug" }, tekst: `Iteratie ${it}, achterwaarts: p${i} op lengte L${i} langs de lijn naar p${i + 1}.` };
    }
    p[0] = { ...p0 };
    yield { iteraties: it, fout: dist(p[n], t), klaar: false, mark: { punt: 0, fase: "heen" }, tekst: `Iteratie ${it}, voorwaarts: de basis (p0) terug op zijn vaste plek.` };
    for (let i = 1; i <= n; i++) {
      p[i] = add(p[i - 1], mul(norm(sub(p[i], p[i - 1])), L[i - 1]));
      yield { iteraties: it, fout: dist(p[n], t), klaar: false, mark: { punt: i, anker: i - 1, fase: "heen" }, tekst: `Iteratie ${it}, voorwaarts: p${i} op lengte L${i - 1} langs de lijn naar p${i - 1}.` };
    }
    if (dist(p[n], t) < TOL) return { iteraties: it, fout: dist(p[n], t), klaar: true, tekst: `Klaar na ${it} iteratie(s).` };
  }
  return { iteraties: maxIter, fout: dist(p[n], t), klaar: false, tekst: `Gestopt na ${maxIter} iteraties (maximum).` };
}

const maakGen = (k) => (k === "ccd" ? ccd(arm.ccd, doel, +ui.iter.value) : fabrik(arm.fabrik, doel, +ui.iter.value, lengtes));
const actief = () => (ui.algo.value === "beide" ? ["ccd", "fabrik"] : [ui.algo.value]);

// Live: elke keer dat het doel beweegt, volledig oplossen vanaf de huidige pose.
function losOp() {
  for (const k of actief()) {
    const g = maakGen(k);
    let r;
    while (!(r = g.next()).done);
    stand[k] = r.value;
    markering[k] = null;
  }
}

// Stapmodus: één deelstap (of een hele iteratie) per klik.
function stap(heleRonde) {
  for (const k of actief()) {
    if (stand[k]?.klaar && !gen[k]) continue;
    if (!gen[k]) gen[k] = maakGen(k);
    for (;;) {
      const r = gen[k].next();
      if (r.done) { stand[k] = r.value; gen[k] = null; markering[k] = null; break; }
      stand[k] = r.value;
      markering[k] = r.value.mark;
      if (!heleRonde) break;
      // een hele iteratie: CCD is rond bij gewricht 0, FABRIK na de laatste voorwaartse stap
      if (k === "ccd" && r.value.mark?.gewricht === 0) break;
      if (k === "fabrik" && (r.value.mark?.gestrekt || (r.value.mark?.fase === "heen" && r.value.mark.punt === arm.fabrik.length - 1))) break;
    }
  }
  teken();
}

// ───── tekenen ─────
function tekenArm(k, p, dik = 9) {
  const kl = KLEUR[k];
  ctx.lineCap = "round";
  ctx.lineWidth = dik;
  ctx.strokeStyle = kl + "cc";
  ctx.beginPath();
  ctx.moveTo(p[0].x, p[0].y);
  for (let i = 1; i < p.length; i++) ctx.lineTo(p[i].x, p[i].y);
  ctx.stroke();
  for (let i = 0; i < p.length; i++) {
    ctx.beginPath();
    ctx.arc(p[i].x, p[i].y, i === 0 ? 9 : 6, 0, Math.PI * 2);
    ctx.fillStyle = i === 0 ? "#93a1b0" : "#05070a";
    ctx.fill();
    ctx.lineWidth = 2;
    ctx.strokeStyle = kl;
    ctx.stroke();
  }
}

function tekenMarkering(k, m) {
  if (!m) return;
  const p = arm[k];
  ctx.save();
  ctx.setLineDash([5, 5]);
  ctx.lineWidth = 1.5;
  if (k === "ccd" && m.gewricht !== undefined) {
    const g = p[m.gewricht];
    ctx.strokeStyle = "#ffffff99";
    for (const q of [m.van, doel]) { ctx.beginPath(); ctx.moveTo(g.x, g.y); ctx.lineTo(q.x, q.y); ctx.stroke(); }
    ctx.setLineDash([]);
    // boogje van de oude naar de nieuwe richting van de punt
    const a0 = Math.atan2(m.van.y - g.y, m.van.x - g.x), a1 = Math.atan2(m.naar.y - g.y, m.naar.x - g.x);
    let d = a1 - a0; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI;
    ctx.strokeStyle = KLEUR.ccd;
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.arc(g.x, g.y, 34, a0, a0 + d, d < 0); ctx.stroke();
    ctx.beginPath(); ctx.arc(g.x, g.y, 13, 0, Math.PI * 2); ctx.stroke();
  }
  if (k === "fabrik" && m.punt !== undefined) {
    const q = p[m.punt];
    ctx.setLineDash([]);
    ctx.strokeStyle = m.fase === "terug" ? "#ff6b5a" : "#7dffb0";
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.arc(q.x, q.y, 13, 0, Math.PI * 2); ctx.stroke();
    if (m.anker !== undefined) {
      const a = p[m.anker];
      ctx.setLineDash([5, 5]);
      ctx.beginPath(); ctx.arc(a.x, a.y, dist(a, q), 0, Math.PI * 2); ctx.stroke();
    }
  }
  ctx.restore();
}

function teken() {
  ctx.clearRect(0, 0, B, H);
  // raster
  ctx.strokeStyle = "rgba(79,214,200,.06)";
  ctx.lineWidth = 1;
  for (let x = 0; x <= B; x += 40) { ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, H); ctx.stroke(); }
  for (let y = 0; y <= H; y += 40) { ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(B, y); ctx.stroke(); }
  // bereik
  const bereik = lengtes.reduce((a, b) => a + b, 0);
  ctx.save();
  ctx.setLineDash([4, 6]);
  ctx.strokeStyle = "rgba(147,161,176,.35)";
  ctx.beginPath(); ctx.arc(basis.x, basis.y, bereik, 0, Math.PI * 2); ctx.stroke();
  ctx.restore();
  ctx.fillStyle = "rgba(147,161,176,.5)";
  ctx.fillRect(basis.x - 40, basis.y + 9, 80, 4);

  const ks = actief();
  // samen: FABRIK breed eronder, CCD smal erbovenop, zodat je beide ziet als ze samenvallen
  for (const k of [...ks].reverse()) tekenArm(k, arm[k], ks.length > 1 && k === "fabrik" ? 14 : ks.length > 1 ? 5 : 9);
  for (const k of ks) tekenMarkering(k, markering[k]);

  // doel
  ctx.beginPath(); ctx.arc(doel.x, doel.y, 11, 0, Math.PI * 2);
  ctx.strokeStyle = "#fff"; ctx.lineWidth = 2; ctx.stroke();
  ctx.beginPath(); ctx.moveTo(doel.x - 16, doel.y); ctx.lineTo(doel.x + 16, doel.y); ctx.moveTo(doel.x, doel.y - 16); ctx.lineTo(doel.x, doel.y + 16); ctx.stroke();

  // statistieken
  ui.stats.innerHTML = ks.map((k) => {
    const s = stand[k];
    const fout = s ? s.fout.toFixed(1).replace(".", ",") : "–";
    const st = !s ? "" : s.buiten ? "buiten bereik" : s.klaar ? "doel bereikt" : gen[k] ? "bezig" : "niet binnen het maximum";
    return `<div class="ik-stat" style="--k:${KLEUR[k]}"><strong>${NAAM[k]}</strong><span>${s?.iteraties ?? 0} iteratie(s)</span><span>afstand tot doel ${fout} px</span><span>${st}</span></div>`;
  }).join("");
  const laatste = ks.map((k) => stand[k]?.tekst && ui.stapmodus.checked ? `<strong style="color:${KLEUR[k]}">${NAAM[k]}:</strong> ${stand[k].tekst}` : "").filter(Boolean);
  ui.uitleg.innerHTML = laatste.join("<br>") || (ui.stapmodus.checked ? "Klik op <em>Volgende stap</em> om de oplosser één deelstap te laten zetten." : "Sleep het doel (wit kruis) of klik ergens om het te verplaatsen.");
}

// ───── invoer ─────
function naarCanvas(e) {
  const r = doek.getBoundingClientRect();
  return { x: ((e.clientX - r.left) / r.width) * B, y: ((e.clientY - r.top) / r.height) * H };
}
let slepen = false;
function zetDoel(p) {
  doel = { x: Math.max(8, Math.min(B - 8, p.x)), y: Math.max(8, Math.min(H - 8, p.y)) };
  if (ui.stapmodus.checked) {
    for (const k of ["ccd", "fabrik"]) { gen[k] = null; markering[k] = null; stand[k] = { iteraties: 0, fout: dist(arm[k][arm[k].length - 1], doel), klaar: false, tekst: "Nieuw doel: klik op Volgende stap." }; }
  } else losOp();
  teken();
}
doek.addEventListener("pointerdown", (e) => { slepen = true; doek.setPointerCapture(e.pointerId); zetDoel(naarCanvas(e)); });
doek.addEventListener("pointermove", (e) => { if (slepen) zetDoel(naarCanvas(e)); });
doek.addEventListener("pointerup", () => (slepen = false));
doek.addEventListener("pointercancel", () => (slepen = false));
doek.addEventListener("keydown", (e) => {
  const d = e.shiftKey ? 20 : 5;
  const m = { ArrowLeft: [-d, 0], ArrowRight: [d, 0], ArrowUp: [0, -d], ArrowDown: [0, d] }[e.key];
  if (m) { e.preventDefault(); zetDoel({ x: doel.x + m[0], y: doel.y + m[1] }); }
});

function stapKnoppen() {
  const aan = ui.stapmodus.checked;
  ui.stap.hidden = ui.ronde.hidden = !aan;
}
ui.segmenten.addEventListener("input", () => { ui.segUit.textContent = ui.segmenten.value; maakArm(); if (!ui.stapmodus.checked) losOp(); teken(); });
ui.iter.addEventListener("input", () => { ui.iterUit.textContent = ui.iter.value; if (!ui.stapmodus.checked) { maakArm(); losOp(); } teken(); });
ui.algo.addEventListener("change", () => { if (!ui.stapmodus.checked) losOp(); teken(); });
ui.stapmodus.addEventListener("change", () => { stapKnoppen(); maakArm(); if (!ui.stapmodus.checked) losOp(); teken(); });
ui.stap.addEventListener("click", () => stap(false));
ui.ronde.addEventListener("click", () => stap(true));
ui.reset.addEventListener("click", () => { maakArm(); if (!ui.stapmodus.checked) losOp(); teken(); });

// scherp op hoge-dpi-schermen
const dpr = Math.min(window.devicePixelRatio || 1, 2);
doek.width = B * dpr; doek.height = H * dpr;
ctx.scale(dpr, dpr);

document.querySelector(".ik-paneel").hidden = false;
stapKnoppen();
maakArm();
losOp();
teken();
