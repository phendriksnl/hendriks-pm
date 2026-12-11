// Lab robotica, deel 2: FMCW-mmWave-radar. We maken het IF-signaal (zender gemengd met echo) van 64 chirps na
// en doen er een 2D-FFT op: per chirp over de samples (afstand), daarna per afstandsbin over de chirps (snelheid).

const $ = (id) => document.getElementById(id);
const chirpDoek = $("radar-chirp"), rdDoek = $("radar-rd");
if (chirpDoek && rdDoek) {
  const cc = chirpDoek.getContext("2d"), cr = rdDoek.getContext("2d");
  const C = 299792458, F0 = 60.25e9, LAMBDA = C / F0;
  const NS = 256, NC = 64, TR = 60e-6, TC = 100e-6; // samples per chirp, chirps, hellingtijd, chirpperiode
  const ui = {
    bw: $("radar-bw"), bwUit: $("radar-bw-uit"),
    ra: $("radar-ra"), raUit: $("radar-ra-uit"), va: $("radar-va"), vaUit: $("radar-va-uit"),
    tb: $("radar-tb"), rb: $("radar-rb"), rbUit: $("radar-rb-uit"), vb: $("radar-vb"), vbUit: $("radar-vb-uit"),
    info: $("radar-info"),
  };
  const nl = (x, d = 2) => x.toFixed(d).replace(".", ",");

  // ───── FFT (radix-2, in place) ─────
  function fft(re, im) {
    const n = re.length;
    for (let i = 1, j = 0; i < n; i++) {
      let bit = n >> 1;
      for (; j & bit; bit >>= 1) j ^= bit;
      j ^= bit;
      if (i < j) { [re[i], re[j]] = [re[j], re[i]]; [im[i], im[j]] = [im[j], im[i]]; }
    }
    for (let len = 2; len <= n; len <<= 1) {
      const a = -2 * Math.PI / len, wr = Math.cos(a), wi = Math.sin(a);
      for (let i = 0; i < n; i += len) {
        let cr_ = 1, ci = 0;
        for (let j = 0; j < len / 2; j++) {
          const ur = re[i + j], ui_ = im[i + j];
          const vr = re[i + j + len / 2] * cr_ - im[i + j + len / 2] * ci;
          const vi = re[i + j + len / 2] * ci + im[i + j + len / 2] * cr_;
          re[i + j] = ur + vr; im[i + j] = ui_ + vi;
          re[i + j + len / 2] = ur - vr; im[i + j + len / 2] = ui_ - vi;
          [cr_, ci] = [cr_ * wr - ci * wi, cr_ * wi + ci * wr];
        }
      }
    }
  }
  const hann = (n) => Float64Array.from({ length: n }, (_, i) => 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / (n - 1)));
  const wS = hann(NS), wC = hann(NC);

  let zaad = 3;
  const rnd = () => ((zaad = (zaad * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
  const gauss = () => { const u = rnd() || 1e-9, v = rnd(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v); };

  // kleurenkaart: donkerblauw → cyaan → amber → wit
  const stops = [[0, 2, 3, 8], [0.35, 10, 60, 90], [0.6, 79, 214, 200], [0.8, 255, 181, 71], [1, 255, 250, 240]];
  function kleur(x) {
    for (let k = 0; k < stops.length - 1; k++) {
      const a = stops[k], b = stops[k + 1];
      if (x <= b[0]) { const t = (x - a[0]) / (b[0] - a[0]); return [a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]; }
    }
    return stops[stops.length - 1].slice(1);
  }

  const doelen = () => {
    const d = [{ r: +ui.ra.value, v: +ui.va.value, rcs: 1 }];
    if (ui.tb.checked) d.push({ r: +ui.rb.value, v: +ui.vb.value, rcs: 0.8 });
    return d;
  };

  function bereken() {
    const B = +ui.bw.value * 1e9;
    const dR = C / (2 * B), rMax = NS * dR, vMax = LAMBDA / (4 * TC), dV = LAMBDA / (2 * NC * TC);
    const ds = doelen();
    zaad = 3;
    // IF-signaal: per doel een complexe toon met frequentie ∝ afstand en een fase die per chirp ∝ snelheid draait
    const re = Array.from({ length: NC }, () => new Float64Array(NS)), im = Array.from({ length: NC }, () => new Float64Array(NS));
    for (let k = 0; k < NC; k++) {
      for (const d of ds) {
        const amp = d.rcs * Math.min(4, (6 / Math.max(d.r, 0.3)) ** 2); // radarvergelijking: vermogen ∝ 1/R⁴, amplitude ∝ 1/R²
        const bin = (2 * B * d.r) / C; // beatfrequentie in FFT-bins (kan boven NS uitkomen: aliasing)
        const fase0 = (4 * Math.PI * (d.r + d.v * k * TC)) / LAMBDA;
        for (let n = 0; n < NS; n++) {
          const f = 2 * Math.PI * bin * n / NS + fase0;
          re[k][n] += amp * Math.cos(f); im[k][n] += amp * Math.sin(f);
        }
      }
      for (let n = 0; n < NS; n++) { re[k][n] += gauss() * 0.02; im[k][n] += gauss() * 0.02; }
    }
    // afstands-FFT per chirp
    for (let k = 0; k < NC; k++) {
      for (let n = 0; n < NS; n++) { re[k][n] *= wS[n]; im[k][n] *= wS[n]; }
      fft(re[k], im[k]);
    }
    // snelheids-FFT per afstandsbin
    const mag = new Float32Array(NS * NC);
    const kr = new Float64Array(NC), ki = new Float64Array(NC);
    let max = 1e-12, pk = 0;
    for (let n = 0; n < NS; n++) {
      for (let k = 0; k < NC; k++) { kr[k] = re[k][n] * wC[k]; ki[k] = im[k][n] * wC[k]; }
      fft(kr, ki);
      for (let k = 0; k < NC; k++) {
        const ks = (k + NC / 2) % NC; // fftshift: snelheid 0 in het midden
        const m = kr[k] * kr[k] + ki[k] * ki[k];
        mag[ks * NS + n] = m;
        if (m > max) { max = m; pk = ks * NS + n; }
      }
    }
    return { B, dR, rMax, vMax, dV, ds, mag, max, pk };
  }

  function tekenChirp(r) {
    const w = chirpDoek.width, h = chirpDoek.height, l = 46, b = h - 26, t = 14;
    cc.fillStyle = "#020305"; cc.fillRect(0, 0, w, h);
    cc.font = "12px ui-monospace, monospace"; cc.fillStyle = "#93a1b0";
    cc.fillText("f", 12, t + 8); cc.fillText("t", w - 14, b + 4);
    cc.fillText("f₀", 12, b); cc.fillText("f₀+B", 4, t + 26);
    cc.strokeStyle = "#93a1b0"; cc.lineWidth = 1;
    cc.beginPath(); cc.moveTo(l, t); cc.lineTo(l, b); cc.lineTo(w - 20, b); cc.stroke();
    const periode = (w - l - 30) / 3, helling = periode * (TR / TC);
    const vertraging = Math.min(0.45, (r.ds[0].r / Math.max(r.rMax, 1)) * 0.45) * helling; // sterk overdreven
    const ramp = (x0, kleur) => {
      cc.strokeStyle = kleur; cc.lineWidth = 2;
      for (let i = 0; i < 3; i++) {
        const s = l + 4 + i * periode + x0;
        cc.beginPath(); cc.moveTo(s, b - 4); cc.lineTo(s + helling, t + 20); cc.stroke();
      }
    };
    ramp(0, "#ffb547");
    ramp(vertraging, "#4fd6c8");
    // beatfrequentie: het verticale verschil tussen zender en echo
    const xm = l + 4 + helling * 0.6 + vertraging, slope = (b - 4 - (t + 20)) / helling;
    const yTx = b - 4 - (xm - (l + 4)) * slope, yRx = b - 4 - (xm - (l + 4) - vertraging) * slope;
    cc.strokeStyle = "#fff"; cc.lineWidth = 1; cc.setLineDash([3, 3]);
    cc.beginPath(); cc.moveTo(xm, yTx); cc.lineTo(xm, yRx); cc.stroke(); cc.setLineDash([]);
    cc.fillStyle = "#fff"; cc.fillText("f_b", xm + 6, (yTx + yRx) / 2 + 4);
    cc.fillStyle = "#ffb547"; cc.fillText("zender", w - 150, t + 10);
    cc.fillStyle = "#4fd6c8"; cc.fillText("echo (vertraging overdreven)", w - 230, t + 26);
  }

  function tekenRD(r) {
    const img = cr.createImageData(NS, NC);
    const dbMax = 10 * Math.log10(r.max), bereik = 50;
    for (let i = 0; i < NS * NC; i++) {
      const db = 10 * Math.log10(r.mag[i] + 1e-20) - dbMax;
      const x = Math.max(0, Math.min(1, (db + bereik) / bereik));
      const [R, G, Bk] = kleur(x);
      const y = NC - 1 - Math.floor(i / NS), n = i % NS, j = (y * NS + n) * 4; // positieve snelheid boven
      img.data[j] = R; img.data[j + 1] = G; img.data[j + 2] = Bk; img.data[j + 3] = 255;
    }
    const tmp = document.createElement("canvas"); tmp.width = NS; tmp.height = NC;
    tmp.getContext("2d").putImageData(img, 0, 0);
    const w = rdDoek.width, h = rdDoek.height, l = 50, b = h - 30;
    cr.fillStyle = "#020305"; cr.fillRect(0, 0, w, h);
    cr.imageSmoothingEnabled = false;
    cr.drawImage(tmp, l, 6, w - l - 8, b - 6);
    cr.font = "12px ui-monospace, monospace"; cr.fillStyle = "#93a1b0";
    for (let i = 0; i <= 4; i++) {
      const x = l + (i / 4) * (w - l - 8);
      cr.fillText(nl((r.rMax * i) / 4, 1) + " m", Math.min(x - 14, w - 60), h - 10);
    }
    cr.fillText("+" + nl(r.vMax, 1), 4, 16); cr.fillText("0 m/s", 4, (b + 6) / 2 + 4); cr.fillText("−" + nl(r.vMax, 1), 4, b);
    cr.strokeStyle = "rgba(255,255,255,.15)"; cr.beginPath(); cr.moveTo(l, (b + 6) / 2); cr.lineTo(w - 8, (b + 6) / 2); cr.stroke();
  }

  function werkBij() {
    ui.bwUit.textContent = nl(+ui.bw.value, 1) + " GHz";
    ui.raUit.textContent = nl(+ui.ra.value) + " m"; ui.vaUit.textContent = nl(+ui.va.value, 1) + " m/s";
    ui.rbUit.textContent = nl(+ui.rb.value) + " m"; ui.vbUit.textContent = nl(+ui.vb.value, 1) + " m/s";
    ui.rb.disabled = ui.vb.disabled = !ui.tb.checked;
    const r = bereken();
    tekenChirp(r);
    tekenRD(r);
    const a = r.ds[0], S = r.B / TR, fb = (2 * S * a.r) / C, tau = (2 * a.r) / C;
    const pkR = (r.pk % NS) * r.dR, pkV = (Math.floor(r.pk / NS) - NC / 2) * r.dV;
    const alias = r.ds.some((d) => d.r >= r.rMax) ? `<p class="waarschuwing">Een doel ligt voorbij het maximale bereik van ${nl(r.rMax, 1)} m: het verschijnt op de verkeerde afstand (aliasing). Verlaag de bandbreedte of verhoog de samplefrequentie.</p>` : "";
    ui.info.innerHTML = `<dl>
<dt>afstandsresolutie</dt><dd>${nl(r.dR * 100, 1)} cm <span>= c / 2B</span></dd>
<dt>maximaal bereik</dt><dd>${nl(r.rMax, 1)} m <span>= ${NS} bins × resolutie</span></dd>
<dt>snelheidsresolutie</dt><dd>${nl(r.dV)} m/s <span>= λ / 2·N·T<sub>c</sub></span></dd>
<dt>maximale snelheid</dt><dd>±${nl(r.vMax, 1)} m/s <span>= λ / 4T<sub>c</sub></span></dd>
<dt>doel A</dt><dd>echo na ${nl(tau * 1e9, 1)} ns, beatfrequentie ${nl(fb / 1e6, 2)} MHz</dd>
<dt>sterkste piek</dt><dd>${nl(pkR)} m, ${pkV >= 0 ? "+" : "−"}${nl(Math.abs(pkV))} m/s</dd>
</dl>${alias}`;
  }

  for (const el of [ui.bw, ui.ra, ui.va, ui.rb, ui.vb]) el.addEventListener("input", werkBij);
  ui.tb.addEventListener("change", werkBij);
  werkBij();
}
