// System Inspector: laat zien hoe deze pagina in elkaar zit. Build-info komt uit /build.json
// (geschreven door de Rust-generator), de rest meet de browser zelf.

const kb = (n) => (n >= 1024 * 1024 ? (n / 1048576).toFixed(2) + " MB" : (n / 1024).toFixed(1) + " kB");
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

const PAD = `<svg viewBox="0 0 360 214" role="img" aria-label="Pad van bron tot browser">
<defs><marker id="pijl" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto"><path d="M0 0L8 4L0 8z" fill="#4fd6c8"/></marker></defs>
<g font-family="ui-monospace,monospace" font-size="10" fill="#d9e0e8">
<g stroke="#4fd6c8" stroke-width="1" fill="rgba(79,214,200,.06)">
<rect x="4" y="4" width="160" height="34" rx="5"/><rect x="196" y="4" width="160" height="34" rx="5"/>
<rect x="196" y="62" width="160" height="34" rx="5"/><rect x="4" y="62" width="160" height="34" rx="5"/>
<rect x="4" y="120" width="160" height="34" rx="5"/><rect x="196" y="120" width="160" height="34" rx="5"/>
<rect x="100" y="176" width="160" height="34" rx="5" stroke="#ffb547" fill="rgba(255,181,71,.08)"/></g>
<g stroke="#4fd6c8" marker-end="url(#pijl)"><path d="M164 21H194"/><path d="M276 38V60"/><path d="M196 79H166"/><path d="M84 96V118"/><path d="M164 137H194"/><path d="M276 154V166L250 176"/></g>
<text x="12" y="19">inhoud/*.md, *.toml</text><text x="12" y="32" fill="#93a1b0">Markdown + TOML</text>
<text x="204" y="19">bouw (Rust)</text><text x="204" y="32" fill="#93a1b0">HTML, MathML, JSON-LD</text>
<text x="204" y="77">flex (Rust → WASM)</text><text x="204" y="90" fill="#93a1b0">wasm32, geen bindgen</text>
<text x="12" y="77">dist/ (statisch)</text><text x="12" y="90" fill="#93a1b0">HTML · CSS · JS · WASM</text>
<text x="12" y="135">NixOS-LXC (Proxmox)</text><text x="12" y="148" fill="#93a1b0">Caddy :80, Friesland</text>
<text x="204" y="135">Caddy (Hetzner)</text><text x="204" y="148" fill="#93a1b0">TLS, HTTP/2–3</text>
<text x="112" y="191" fill="#ffb547">jouw browser</text><text x="112" y="204" fill="#93a1b0">+ WebGL2-shaders</text>
</g></svg>`;

export function maakInspector(fx) {
  const el = document.createElement("aside");
  el.className = "inspector";
  el.setAttribute("aria-label", "System Inspector");
  el.hidden = true;
  document.body.append(el);
  let build = null, klok = 0;

  fetch("/build.json", { cache: "no-store" }).then((r) => r.json()).then((b) => { build = b; vul(); }).catch(() => {});

  function paginaInfo() {
    const nav = performance.getEntriesByType("navigation")[0];
    const res = performance.getEntriesByType("resource");
    const per = { html: nav ? nav.decodedBodySize : 0 };
    let over = nav ? nav.transferSize : 0;
    for (const r of res) {
      const ext = (r.name.split("?")[0].match(/\.(\w+)$/) || [])[1] || "anders";
      per[ext] = (per[ext] || 0) + r.decodedBodySize;
      over += r.transferSize || 0;
    }
    return { per, over, aantal: res.length + 1, laadtijd: nav ? Math.round(nav.domContentLoadedEventEnd) : null };
  }

  function seo() {
    const typen = [...document.querySelectorAll('script[type="application/ld+json"]')].map((s) => { try { return JSON.parse(s.textContent)["@type"]; } catch { return "?"; } });
    const koppen = [...document.querySelectorAll("main h1, main h2")].slice(0, 12).map((h) => `${h.tagName.toLowerCase()} ${h.textContent.trim().slice(0, 42)}`);
    return { typen, koppen, woorden: document.querySelector("main").innerText.split(/\s+/).filter(Boolean).length };
  }

  function vul() {
    if (el.hidden) return;
    const p = paginaInfo();
    const s = seo();
    const per = Object.entries(p.per).filter(([, n]) => n > 0).sort((a, b) => b[1] - a[1]);
    const max = Math.max(1, ...per.map(([, n]) => n));
    const grootste = build ? [...build.bestanden].sort((a, b) => b[1] - a[1]).slice(0, 10) : [];
    const totaal = build ? build.bestanden.reduce((t, [, n]) => t + n, 0) : 0;
    el.innerHTML = `
<h2>System Inspector <button type="button" data-sluit aria-label="Sluiten">Esc</button></h2>
<h3>Build</h3>
<dl>
<dt>commit</dt><dd>${esc(build?.commit ?? "…")}</dd>
<dt>gebouwd</dt><dd>${esc(build?.gebouwd ?? "…")}</dd>
<dt>generator</dt><dd>${esc(build?.generator ?? "…")}</dd>
<dt>rustc</dt><dd>${esc(build?.rustc ?? "…")}</dd>
<dt>site</dt><dd>${build ? `${build.paginas} pagina's, ${build.bestanden.length} bestanden, ${kb(totaal)}` : "…"}</dd>
</dl>
<h3>Deze pagina</h3>
<dl>
<dt>verzoeken</dt><dd>${p.aantal}${p.laadtijd != null ? ` · DOM klaar na ${p.laadtijd} ms` : ""}</dd>
<dt>over de lijn</dt><dd>${p.over ? kb(p.over) : "uit cache"}</dd>
<dt>DOM-knopen</dt><dd>${document.getElementsByTagName("*").length}</dd>
<dt>leesbare tekst</dt><dd>${s.woorden} woorden, zonder JavaScript</dd>
</dl>
${per.map(([t, n]) => `<div>${esc(t)} · ${kb(n)}</div><div class="balk" style="width:${Math.max(2, (n / max) * 100)}%"></div>`).join("")}
<h3>Wat zoekmachines lezen</h3>
<dl><dt>JSON-LD</dt><dd>${esc(s.typen.join(", "))}</dd></dl>
${s.koppen.map((k) => `<div>${esc(k)}</div>`).join("")}
<h3>Render</h3>
<dl>
<dt>GPU</dt><dd>${esc(fx?.info.renderer ?? "geen WebGL2")}</dd>
<dt>canvas</dt><dd>${esc(fx?.info.resolutie ?? "-")}</dd>
<dt>fps</dt><dd data-fps>${fx ? fx.info.fps : "-"}</dd>
<dt>scène</dt><dd data-scene>${esc(fx?.info.scene ?? "-")}</dd>
<dt>beweging</dt><dd>${matchMedia("(prefers-reduced-motion: reduce)").matches ? "verminderd (stilstaand beeld)" : "normaal"}</dd>
</dl>
<h3>Van bron tot browser</h3>
${PAD}
<h3>Grootste bestanden</h3>
<div class="bestanden">${grootste.map(([n, g]) => `<div><span>${esc(n)}</span><span>${kb(g)}</span></div>`).join("")}</div>`;
  }

  el.addEventListener("click", (e) => { if (e.target.closest("[data-sluit]")) api.toggle(false); });

  const api = {
    toggle(aan = el.hidden) {
      el.hidden = !aan;
      clearInterval(klok);
      if (aan) {
        vul();
        klok = setInterval(() => {
          const f = el.querySelector("[data-fps]"), s = el.querySelector("[data-scene]");
          if (f && fx) f.textContent = fx.info.fps;
          if (s && fx) s.textContent = fx.info.scene;
        }, 500);
      }
      return aan;
    },
  };
  return api;
}
