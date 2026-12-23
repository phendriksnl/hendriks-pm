// Lab: twee rekenvoorbeelden uit het veld.
// 1. GPS-inmeten: een meting = waarheid + langzaam verlopende bias (Gauss-Markov) + witte ruis. Middelen haalt de
//    witte ruis weg (σ/√N), de bias niet; RTK haalt beide weg.
// 2. LoRa-zendtijd volgens de formule uit de SX126x-datasheet, de duty cycle die daarbij hoort, en een kanaal vol
//    spelers als pure ALOHA (iedereen zendt wanneer hij wil; overlap = botsing).

const $ = (id) => document.getElementById(id);
const nl = (v, d = 1) => v.toLocaleString("nl-NL", { minimumFractionDigits: d, maximumFractionDigits: d });
const gauss = () => { let u = 0, v = 0; while (!u) u = Math.random(); while (!v) v = Math.random(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v); };
const reduceer = matchMedia("(prefers-reduced-motion: reduce)").matches;

// ═════════════ 1. GPS-inmeten ═════════════
(function gps() {
  const doek = $("gps-doek"), grafiek = $("gps-grafiek");
  if (!doek) return;
  const ctx = doek.getContext("2d"), g = grafiek.getContext("2d");
  const W = 720, H = 400, GW = 720, GH = 170;
  // σ wit, σ bias (m), correlatietijd bias (s)
  const ONTVANGERS = {
    open: { naam: "Telefoon, open veld", wit: 1.6, bias: 1.4, tau: 90 },
    bos: { naam: "Telefoon, tussen bomen", wit: 4.5, bias: 3.5, tau: 60 },
    los: { naam: "Losse GNSS-module (dual-band)", wit: 0.7, bias: 0.6, tau: 120 },
    rtk: { naam: "RTK-fix", wit: 0.012, bias: 0.008, tau: 300 },
  };
  const ui = { ontv: $("gps-ontvanger"), snel: $("gps-snel"), speel: $("gps-speel"), reset: $("gps-reset"), stats: $("gps-stats") };
  let o, t, bias, punten, loopt = true, vorige = 0;

  function reset() {
    o = ONTVANGERS[ui.ontv.value];
    t = 0; punten = [];
    bias = { x: gauss() * o.bias, y: gauss() * o.bias };
  }
  function meet() {
    const a = Math.exp(-1 / o.tau), s = o.bias * Math.sqrt(1 - a * a); // Gauss-Markov, 1 Hz
    bias = { x: a * bias.x + s * gauss(), y: a * bias.y + s * gauss() };
    t++;
    punten.push({ x: bias.x + o.wit * gauss(), y: bias.y + o.wit * gauss() });
  }
  const gemiddelde = () => {
    const n = punten.length || 1;
    return { x: punten.reduce((s, p) => s + p.x, 0) / n, y: punten.reduce((s, p) => s + p.y, 0) / n };
  };
  function eenheid(m) { return m < 1 ? `${nl(m * 100, m < 0.1 ? 1 : 0)} cm` : `${nl(m, 1)} m`; }

  function teken() {
    const schaal = 175 / (2.6 * Math.hypot(o.wit, o.bias)); // px per meter
    const cx = W / 2, cy = H / 2;
    ctx.fillStyle = "#020305"; ctx.fillRect(0, 0, W, H);
    // raster met een nette stap
    const stappen = [0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10];
    const stap = stappen.find((s) => s * schaal >= 40) || 10;
    ctx.strokeStyle = "rgba(120,160,190,.12)"; ctx.lineWidth = 1; ctx.font = "11px ui-monospace,monospace"; ctx.fillStyle = "#5d6b7a";
    for (let i = -20; i <= 20; i++) {
      const x = cx + i * stap * schaal, y = cy + i * stap * schaal;
      if (x > 0 && x < W) { ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, H); ctx.stroke(); }
      if (y > 0 && y < H) { ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(W, y); ctx.stroke(); }
    }
    ctx.fillText(`raster ${eenheid(stap)}`, 10, H - 10);
    // metingen, oudste vaag
    const n = punten.length;
    punten.forEach((p, i) => {
      const a = 0.15 + 0.6 * (i / Math.max(n, 1));
      ctx.fillStyle = `rgba(79,214,200,${a})`;
      ctx.beginPath(); ctx.arc(cx + p.x * schaal, cy - p.y * schaal, 2.2, 0, 7); ctx.fill();
    });
    // waarheid
    ctx.strokeStyle = "#fff"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.moveTo(cx - 9, cy); ctx.lineTo(cx + 9, cy); ctx.moveTo(cx, cy - 9); ctx.lineTo(cx, cy + 9); ctx.stroke();
    ctx.fillStyle = "#fff"; ctx.font = "12px system-ui,sans-serif"; ctx.fillText("echte plek", cx + 12, cy - 10);
    if (n) {
      const m = gemiddelde(), mx = cx + m.x * schaal, my = cy - m.y * schaal;
      // 95%-cirkel van één losse meting rond de waarheid (2,45σ voor 2D)
      const s1 = Math.hypot(o.wit, o.bias) / Math.SQRT2;
      ctx.strokeStyle = "rgba(255,181,71,.35)"; ctx.setLineDash([4, 4]); ctx.lineWidth = 1;
      ctx.beginPath(); ctx.arc(cx, cy, 2.45 * s1 * schaal, 0, 7); ctx.stroke(); ctx.setLineDash([]);
      ctx.fillStyle = "rgba(255,181,71,.7)"; ctx.fillText("95% van losse metingen", cx + 2.45 * s1 * schaal * 0.72 + 6, cy + 2.45 * s1 * schaal * 0.72 + 14);
      // gemiddelde
      ctx.strokeStyle = "#ffb547"; ctx.lineWidth = 2;
      ctx.beginPath(); ctx.arc(mx, my, 6, 0, 7); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(cx, cy); ctx.lineTo(mx, my); ctx.stroke();
    }
    tekenGrafiek();
  }
  const fouten = [];
  function tekenGrafiek() {
    g.fillStyle = "#020305"; g.fillRect(0, 0, GW, GH);
    const max = Math.max(1, fouten.length), top = Math.max(...fouten.map((f) => f.echt), o.wit * 1.2, 1e-6);
    const X = (i) => 40 + (i / Math.max(max - 1, 1)) * (GW - 56), Y = (v) => GH - 22 - (v / top) * (GH - 36);
    g.strokeStyle = "rgba(120,160,190,.2)"; g.beginPath(); g.moveTo(40, 8); g.lineTo(40, GH - 22); g.lineTo(GW - 10, GH - 22); g.stroke();
    g.font = "11px ui-monospace,monospace"; g.fillStyle = "#5d6b7a";
    g.fillText(eenheid(top), 2, 16); g.fillText("0", 26, GH - 22); g.fillText(`${max} s`, GW - 46, GH - 6);
    const lijn = (kleur, waarde, stippel) => {
      g.strokeStyle = kleur; g.lineWidth = 1.6; g.setLineDash(stippel ? [5, 4] : []);
      g.beginPath(); fouten.forEach((f, i) => (i ? g.lineTo(X(i), Y(waarde(f))) : g.moveTo(X(i), Y(waarde(f))))); g.stroke(); g.setLineDash([]);
    };
    if (fouten.length > 1) {
      lijn("#8b98a7", (f) => f.theorie, true);
      lijn("#ffb547", (f) => f.echt);
      g.fillStyle = "#ffb547"; g.fillText("fout van het gemiddelde", 50, 18);
      g.fillStyle = "#8b98a7"; g.fillText("σ/√N als alle ruis wit was", 230, 18);
    }
  }
  function stats() {
    const n = punten.length;
    if (!n) { ui.stats.innerHTML = ""; return; }
    const m = gemiddelde(), fout = Math.hypot(m.x, m.y), laatste = punten[n - 1], los = Math.hypot(laatste.x, laatste.y);
    const theorie = Math.hypot(o.wit, o.bias) / Math.sqrt(n);
    fouten.push({ echt: fout, theorie }); if (fouten.length > 600) fouten.shift();
    ui.stats.innerHTML = `<span>metingen <strong>${n}</strong> (${n} s)</span><span>laatste meting <strong>${eenheid(los)}</strong> ernaast</span>` +
      `<span>gemiddelde <strong>${eenheid(fout)}</strong> ernaast</span><span>huidige bias <strong>${eenheid(Math.hypot(bias.x, bias.y))}</strong></span>`;
  }
  function lus(nu) {
    if (loopt && nu - vorige > 1000 / (+ui.snel.value * 4)) {
      vorige = nu;
      if (punten.length < 600) { meet(); stats(); teken(); }
    }
    requestAnimationFrame(lus);
  }
  ui.ontv.addEventListener("change", () => { reset(); fouten.length = 0; stats(); teken(); });
  ui.reset.addEventListener("click", () => { reset(); fouten.length = 0; stats(); teken(); });
  ui.speel.addEventListener("click", () => { loopt = !loopt; ui.speel.textContent = loopt ? "Pauze" : "Verder meten"; });
  reset(); teken();
  if (reduceer) { loopt = false; ui.speel.textContent = "Start meten"; }
  requestAnimationFrame(lus);
})();

// ═════════════ 2. LoRa-zendtijd ═════════════
(function lora() {
  const doek = $("lora-doek");
  if (!doek) return;
  const ctx = doek.getContext("2d"), W = 720, H = 210;
  const ui = {
    preset: $("lora-preset"), sf: $("lora-sf"), sfUit: $("lora-sf-uit"), bw: $("lora-bw"), cr: $("lora-cr"),
    pre: $("lora-pre"), pl: $("lora-pl"), plUit: $("lora-pl-uit"), dc: $("lora-dc"),
    spelers: $("lora-spelers"), spelersUit: $("lora-spelers-uit"), int: $("lora-int"), intUit: $("lora-int-uit"),
    info: $("lora-info"),
  };
  const PRESETS = {
    longfast: { sf: 11, bw: 250, cr: 5, pre: 16 }, mediumfast: { sf: 9, bw: 250, cr: 5, pre: 16 },
    shortfast: { sf: 7, bw: 250, cr: 5, pre: 16 }, meshcore: { sf: 8, bw: 62.5, cr: 8, pre: 16 },
  };

  function zendtijd(sf, bwkHz, cr, pre, pl) {
    const tsym = 2 ** sf / (bwkHz * 1000);           // s
    const de = tsym > 0.016 ? 1 : 0;                  // low data rate optimize
    const n = 8 + Math.max(Math.ceil((8 * pl - 4 * sf + 28 + 16 - 0) / (4 * (sf - 2 * de))) * cr, 0);
    return { tsym, de, npl: n, tpre: (pre + 4.25) * tsym, tpl: n * tsym, toa: (pre + 4.25) * tsym + n * tsym };
  }
  let kanaal = [];
  function bereken() {
    const sf = +ui.sf.value, bw = +ui.bw.value, cr = +ui.cr.value, pre = +ui.pre.value, pl = +ui.pl.value;
    ui.sfUit.textContent = `SF${sf}`; ui.plUit.textContent = `${pl} B`;
    const N = +ui.spelers.value, T = +ui.int.value, dc = +ui.dc.value / 100;
    ui.spelersUit.textContent = N; ui.intUit.textContent = `${T} s`;
    const z = zendtijd(sf, bw, cr, pre, pl);
    const perUur = Math.floor((3600 * dc) / z.toa), minInt = z.toa / dc;
    const G = (N * z.toa) / T, aloha = Math.exp(-2 * G), bitrate = (sf * (bw * 1000) / 2 ** sf) * (4 / cr);
    const ok = T >= minInt;
    ui.info.innerHTML = `<dl>
<dt>Zendtijd per bericht</dt><dd>${nl(z.toa * 1000, 0)} ms<span>preambule ${nl(z.tpre * 1000, 0)} ms + ${z.npl} symbolen van ${nl(z.tsym * 1000, 2)} ms${z.de ? " (low-data-rate aan)" : ""}</span></dd>
<dt>Netto bitsnelheid</dt><dd>${nl(bitrate / 1000, 2)} kbit/s</dd>
<dt>Duty cycle ${nl(dc * 100, dc < 0.01 ? 1 : 0)}%</dt><dd>max. ${perUur} berichten per uur<span>dus hooguit elke ${nl(minInt, 1)} s een bericht per toestel</span></dd>
<dt>Kanaalbelasting</dt><dd>${nl(G * 100, 1)}%<span>${N} spelers × ${nl(z.toa * 1000, 0)} ms / ${T} s</span></dd>
<dt>Kans dat een bericht heel aankomt</dt><dd>${nl(aloha * 100, 0)}%<span>pure ALOHA: e<sup>−2G</sup>, zonder herhalingen</span></dd>
</dl>${ok ? "" : `<p class="waarschuwing">Elke ${T} s zenden mag niet met ${nl(dc * 100, dc < 0.01 ? 1 : 0)}% duty cycle: minimaal elke ${nl(minInt, 1)} s.</p>`}`;
    // simuleer 60 s kanaal: elke speler zendt elke T s met een willekeurige start
    kanaal = [];
    for (let s = 0; s < N; s++) {
      let t0 = Math.random() * T;
      while (t0 < 60) { kanaal.push({ s, t0, t1: t0 + z.toa }); t0 += T * (0.9 + Math.random() * 0.2); }
    }
    kanaal.sort((a, b) => a.t0 - b.t0);
    for (let i = 0; i < kanaal.length; i++) for (let j = i + 1; j < kanaal.length && kanaal[j].t0 < kanaal[i].t1; j++) kanaal[i].bots = kanaal[j].bots = true;
    teken(N);
  }
  function teken(N) {
    ctx.fillStyle = "#020305"; ctx.fillRect(0, 0, W, H);
    const L = 44, B = W - L - 10, rijen = Math.min(N, 24), rh = (H - 40) / Math.max(rijen, 1);
    ctx.font = "11px ui-monospace,monospace"; ctx.fillStyle = "#5d6b7a";
    for (let s = 0; s <= 60; s += 10) { const x = L + (s / 60) * B; ctx.fillText(`${s}s`, x - 8, H - 6); ctx.fillStyle = "rgba(120,160,190,.12)"; ctx.fillRect(x, 8, 1, H - 30); ctx.fillStyle = "#5d6b7a"; }
    let botsingen = 0;
    for (const p of kanaal) {
      if (p.bots) botsingen++;
      if (p.s >= rijen) continue;
      const x = L + (p.t0 / 60) * B, w = Math.max(1.5, ((p.t1 - p.t0) / 60) * B), y = 8 + p.s * rh;
      ctx.fillStyle = p.bots ? "#ff5d73" : "#4fd6c8"; ctx.fillRect(x, y + 1, w, Math.max(2, rh - 2));
    }
    ctx.fillStyle = "#93a1b0"; ctx.fillText(rijen < N ? `${rijen}/${N}` : "speler", 2, 16);
    const tot = kanaal.length || 1;
    ctx.fillStyle = "#ffb547"; ctx.fillText(`${kanaal.length} berichten in 60 s, ${botsingen} gebotst (${nl((100 * botsingen) / tot, 0)}%)`, L + 6, H - 20);
  }
  ui.preset.addEventListener("change", () => {
    const p = PRESETS[ui.preset.value]; if (!p) return;
    ui.sf.value = p.sf; ui.bw.value = p.bw; ui.cr.value = p.cr; ui.pre.value = p.pre; bereken();
  });
  for (const k of ["sf", "bw", "cr", "pre", "pl", "dc", "spelers", "int"]) ui[k].addEventListener("input", () => {
    if (["sf", "bw", "cr", "pre"].includes(k)) ui.preset.value = "eigen";
    bereken();
  });
  bereken();
})();
