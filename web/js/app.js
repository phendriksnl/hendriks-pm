// Laag bovenop de gewone HTML: effecten, showcase-modus (S) en System Inspector (I).
// Zonder JavaScript werkt de site gewoon; dit bestand voegt alleen toe.
import { maakEffecten, SCENES, NAMEN } from "./effecten.js";

const body = document.body;
const knoppen = document.querySelector(".knoppen");
let fx = null;
try {
  fx = maakEffecten(document.getElementById("effect"));
  if (fx) body.classList.add("effect-aan");
} catch (e) {
  console.warn("Effecten uit:", e);
}
if (knoppen) knoppen.hidden = false;

// ── scène volgt de sectie in beeld; hover over een kaart of pijler kiest tijdelijk die scène ──
let sectieScene = body.dataset.scene || "raster";
let hoverScene = null;
let showcaseScene = null;
const kies = () => fx?.naar(showcaseScene ?? hoverScene ?? sectieScene);
if (fx) {
  const secties = [...document.querySelectorAll("main [data-scene], .voet[data-scene]")].filter((el) => !el.matches(".kaart, .pijler"));
  const zichtbaar = new Map();
  const io = new IntersectionObserver((items) => {
    for (const it of items) zichtbaar.set(it.target, it.isIntersecting);
    // de bovenste sectie die de middenlijn raakt wint
    let beste = null;
    for (const el of secties) if (zichtbaar.get(el)) beste = el;
    if (beste) { sectieScene = beste.dataset.scene; kies(); }
  }, { rootMargin: "-45% 0px -45% 0px" });
  secties.forEach((el) => io.observe(el));
  for (const el of document.querySelectorAll(".kaart[data-scene], .pijler[data-scene], .item[data-scene]")) {
    el.addEventListener("pointerenter", () => { hoverScene = el.dataset.scene; kies(); });
    el.addEventListener("pointerleave", () => { hoverScene = null; kies(); });
  }
  kies();
}

// ── showcase ──
const hud = document.createElement("div");
hud.className = "hud";
hud.hidden = true;
hud.innerHTML = `<button type="button" data-r="-1" aria-label="Vorige scène">←</button><strong aria-live="polite"></strong><button type="button" data-r="1" aria-label="Volgende scène">→</button><button type="button" data-r="0">Esc: terug naar de tekst</button>`;
body.append(hud);
const hudNaam = hud.querySelector("strong");
function toonNaam() { hudNaam.textContent = NAMEN[SCENES[fx ? fx.index : 0]] || ""; }
function showcase(aan = !body.classList.contains("showcase")) {
  if (aan && !fx) { melding("Effecten vragen WebGL2; die is in deze browser niet beschikbaar."); return; }
  body.classList.toggle("showcase", aan);
  hud.hidden = !aan;
  document.querySelector('[data-actie="showcase"]')?.setAttribute("aria-pressed", String(aan));
  fx?.showcase(aan);
  showcaseScene = aan ? SCENES[fx.index] : null;
  kies();
  toonNaam();
}
function volgende(r) {
  if (!fx) return;
  showcaseScene = SCENES[(fx.index + r + SCENES.length) % SCENES.length];
  kies();
  toonNaam();
}
hud.addEventListener("click", (e) => {
  const r = e.target.closest("button")?.dataset.r;
  if (r === "0") showcase(false);
  else if (r) volgende(Number(r));
});
document.getElementById("effect").addEventListener("pointerdown", (e) => {
  if (body.classList.contains("showcase")) fx?.puls(e.clientX, e.clientY);
});

function melding(t) {
  const m = Object.assign(document.createElement("div"), { className: "hud", textContent: t });
  body.append(m);
  setTimeout(() => m.remove(), 3500);
}

// ── System Inspector ──
let inspector = null;
async function toggleInspector(aan) {
  if (!inspector) {
    const { maakInspector } = await import("./inspector.js");
    inspector = maakInspector(fx);
  }
  const open = inspector.toggle(aan);
  document.querySelector('[data-actie="inspector"]')?.setAttribute("aria-pressed", String(open));
}

// ── bediening ──
document.addEventListener("click", (e) => {
  const a = e.target.closest("[data-actie]")?.dataset.actie;
  if (a === "showcase") showcase();
  else if (a === "inspector") toggleInspector();
  else if (a === "print") print();
});
document.addEventListener("keydown", (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey || e.target.closest("input, textarea, select, [contenteditable]")) return;
  const k = e.key;
  if (k === "s" || k === "S") showcase();
  else if (k === "i" || k === "I") toggleInspector();
  else if (k === "Escape") { if (body.classList.contains("showcase")) showcase(false); else if (inspector) toggleInspector(false); }
  else if (body.classList.contains("showcase") && (k === "ArrowRight" || k === "ArrowLeft")) { e.preventDefault(); volgende(k === "ArrowRight" ? 1 : -1); }
  else return;
});
