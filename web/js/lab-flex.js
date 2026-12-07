// Lab: FLEX-zender/ontvanger. De Rust-module (flex.wasm) doet modulatie, FFT, demodulatie en BCH;
// deze code tekent alleen de waterval en de zachte bits.

const $ = (id) => document.getElementById(id);
const wv = $("flex-waterval"), oog = $("flex-oog");
const wctx = wv.getContext("2d"), octx = oog.getContext("2d");
const snr = $("flex-snr"), snrUit = $("flex-snr-uit"), status = $("flex-status"), uit = $("flex-uit");
snr.addEventListener("input", () => (snrUit.textContent = `${snr.value} dB`));

const res = await fetch("/flex.wasm");
const { instance } = await WebAssembly.instantiateStreaming(res, {});
const w = instance.exports;

// kleurenkaart (donkerblauw → cyaan → amber → wit)
const kaart = new Uint8ClampedArray(256 * 3);
for (let i = 0; i < 256; i++) {
  const x = i / 255;
  const stops = [[0, 2, 3, 8], [0.35, 10, 60, 90], [0.6, 79, 214, 200], [0.8, 255, 181, 71], [1, 255, 250, 240]];
  let a = stops[0], b = stops[stops.length - 1];
  for (let k = 0; k < stops.length - 1; k++) if (x >= stops[k][0] && x <= stops[k + 1][0]) { a = stops[k]; b = stops[k + 1]; break; }
  const t = (x - a[0]) / (b[0] - a[0] || 1);
  for (let c = 0; c < 3; c++) kaart[i * 3 + c] = a[c + 1] + (b[c + 1] - a[c + 1]) * t;
}

wctx.fillStyle = "#020305";
wctx.fillRect(0, 0, wv.width, wv.height);
let bezig = 0;

function tekenOog() {
  const zp = w.flex_zacht();
  const z = new Float32Array(w.memory.buffer, zp, 256);
  octx.fillStyle = "rgba(2,3,5,0.35)";
  octx.fillRect(0, 0, oog.width, oog.height);
  octx.strokeStyle = "rgba(79,214,200,.25)";
  octx.beginPath(); octx.moveTo(oog.width / 2, 0); octx.lineTo(oog.width / 2, oog.height); octx.stroke();
  for (let i = 0; i < 256; i++) {
    const x = oog.width / 2 + Math.max(-1.4, Math.min(1.4, z[i])) * (oog.width / 3);
    const y = (i / 256) * oog.height;
    octx.fillStyle = Math.abs(z[i]) < 0.3 ? "#ff6b5a" : z[i] > 0 ? "#ffb547" : "#4fd6c8";
    octx.fillRect(x - 1.5, y, 3, 2);
  }
}

function lees() {
  const n = w.flex_tekst_len();
  const p = w.flex_tekst();
  return new TextDecoder().decode(new Uint8Array(w.memory.buffer, p, n).slice());
}

function zend(e) {
  e?.preventDefault();
  const tekst = $("flex-tekst").value || "Hallo vanuit Sneek";
  const bytes = new TextEncoder().encode(tekst).slice(0, 120);
  const ip = w.flex_invoer();
  new Uint8Array(w.memory.buffer, ip, 256).set(bytes);
  const samples = w.flex_zend(bytes.length, Number(snr.value) * 10, $("flex-burst").checked ? 1 : 0, (Math.random() * 2 ** 31) | 1);
  const run = ++bezig;
  uit.textContent = "";
  status.textContent = `${samples} samples (${(samples / 16000).toFixed(2)} s op 16 kHz) uitgezonden, ontvanger luistert…`;
  const rustig = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const img = wctx.createImageData(wv.width, 1);
  const stap = () => {
    if (run !== bezig) return;
    let meer = 1;
    for (let k = 0; k < (rustig ? 1000 : 1) && meer; k++) {
      meer = w.flex_stap();
      if (!meer) break;
      // waterval één rij omlaag schuiven en de nieuwe rij bovenaan zetten
      wctx.drawImage(wv, 0, 0, wv.width, wv.height - 1, 0, 1, wv.width, wv.height - 1);
      const rp = w.flex_rij();
      const rij = new Float32Array(w.memory.buffer, rp, 256);
      for (let x = 0; x < wv.width; x++) {
        const v = Math.round(rij[Math.floor((x * 256) / wv.width)] * 255);
        img.data.set([kaart[v * 3], kaart[v * 3 + 1], kaart[v * 3 + 2], 255], x * 4);
      }
      wctx.putImageData(img, 0, 0);
    }
    const st = w.flex_status();
    tekenOog();
    uit.textContent = lees() || (st & 1 ? "(gesynchroniseerd, eerste blok komt binnen…)" : "–");
    const info = `${st & 1 ? "gesynchroniseerd" : "zoekt synchronisatiewoord"} · hersteld: ${w.flex_hersteld()} bitfouten · onherstelbaar: ${w.flex_kapot()} codewoorden`;
    if (meer) { status.textContent = info; requestAnimationFrame(stap); return; }
    if (!(st & 1)) status.textContent = "Geen synchronisatie gevonden: te veel ruis. Probeer een hogere signaal-ruisverhouding.";
    else if (!(st & 4)) status.textContent = "Wel gesynchroniseerd, maar het kopwoord was onleesbaar. Te veel ruis.";
    else status.textContent = `${info} · ${lees() === tekst.slice(0, 120).replace(/[^\x20-\x7e]/g, "?") ? "✓ foutloos ontvangen" : "✗ niet foutloos"}`;
  };
  requestAnimationFrame(stap);
}

$("flex-form").addEventListener("submit", zend);
zend();
