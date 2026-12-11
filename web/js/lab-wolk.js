// Lab robotica, deel 3: een 3D point cloud van een 16-laags lidar, met de klassieke verwerkingsstappen:
// voxel-filter, grondvlak eruit met RANSAC en objecten vinden met euclidisch clusteren.

const $ = (id) => document.getElementById(id);
const doek = $("wolk-doek");
if (doek) {
  const ctx = doek.getContext("2d");
  const ui = { voxel: $("wolk-voxel"), grond: $("wolk-grond"), cluster: $("wolk-cluster"), stats: $("wolk-stats") };

  // ───── scène (meters, z omhoog) ─────
  const KAMER = { x: 10, y: 7, h: 3 };
  const dozen = [ // [xmin, ymin, zmin, xmax, ymax, zmax]
    [2.2, 1.0, 0, 3.7, 2.0, 1.0], // kist
    [-5.0, -3.9, 0, -1.0, -2.1, 1.5], // busje
    [4.5, -4.0, 0, 5.3, -3.2, 2.0], // kast
  ];
  const cilinders = [[-2, 2.5, 0.25, 1.8], [6.5, -1.2, 0.3, 1.2]]; // [x, y, r, hoogte]: persoon, ton
  const SENSOR = { x: 0, y: 0, z: 1.2 };
  const LAGEN = 16, STAP = 0.4; // ±15°, 0,4° horizontaal

  let zaad = 11;
  const rnd = () => ((zaad = (zaad * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
  const gauss = () => { const u = rnd() || 1e-9, v = rnd(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v); };

  function straal(dx, dy, dz) {
    const { x: ox, y: oy, z: oz } = SENSOR;
    let best = 60;
    if (dz < 0) best = Math.min(best, -oz / dz); // vloer
    // muren van de kamer (binnenkant)
    for (const [d, o, lim] of [[dx, ox, KAMER.x], [dy, oy, KAMER.y]]) {
      if (Math.abs(d) < 1e-9) continue;
      const t = ((d > 0 ? lim : -lim) - o) / d;
      if (t > 0 && t < best && oz + dz * t <= KAMER.h) best = t;
    }
    for (const [x0, y0, z0, x1, y1, z1] of dozen) { // slab-methode
      let tmin = 0, tmax = best;
      for (const [d, o, a, b] of [[dx, ox, x0, x1], [dy, oy, y0, y1], [dz, oz, z0, z1]]) {
        if (Math.abs(d) < 1e-9) { if (o < a || o > b) { tmin = Infinity; break; } continue; }
        let t1 = (a - o) / d, t2 = (b - o) / d;
        if (t1 > t2) [t1, t2] = [t2, t1];
        tmin = Math.max(tmin, t1); tmax = Math.min(tmax, t2);
        if (tmin > tmax) break;
      }
      if (tmin <= tmax && tmin > 0 && tmin < best) best = tmin;
    }
    for (const [cx, cy, r, h] of cilinders) {
      const fx = ox - cx, fy = oy - cy, a = dx * dx + dy * dy, b = fx * dx + fy * dy, c = fx * fx + fy * fy - r * r;
      const disc = b * b - a * c;
      if (a > 1e-9 && disc >= 0) {
        const t = (-b - Math.sqrt(disc)) / a, z = oz + dz * t;
        if (t > 0 && t < best && z >= 0 && z <= h) best = t;
      }
    }
    return best < 60 ? best : null;
  }

  // ───── ruwe scan ─────
  const ruw = [];
  zaad = 11;
  for (let l = 0; l < LAGEN; l++) {
    const el = ((-15 + l * 2) * Math.PI) / 180;
    for (let az = 0; az < 360; az += STAP) {
      const a = (az * Math.PI) / 180;
      const dx = Math.cos(el) * Math.cos(a), dy = Math.cos(el) * Math.sin(a), dz = Math.sin(el);
      const t = straal(dx, dy, dz);
      if (t === null) continue;
      const r = t + gauss() * 0.015;
      ruw.push([SENSOR.x + dx * r, SENSOR.y + dy * r, SENSOR.z + dz * r]);
    }
  }

  // ───── verwerking ─────
  function voxel(p, v) { // één punt per kubus: het gemiddelde
    const m = new Map();
    for (const q of p) {
      const k = Math.floor(q[0] / v) + "," + Math.floor(q[1] / v) + "," + Math.floor(q[2] / v);
      const s = m.get(k);
      if (s) { s[0] += q[0]; s[1] += q[1]; s[2] += q[2]; s[3]++; } else m.set(k, [q[0], q[1], q[2], 1]);
    }
    return [...m.values()].map(([x, y, z, n]) => [x / n, y / n, z / n]);
  }
  function ransac(p) { // vlak met de meeste punten binnen 5 cm, met de eis dat het ongeveer horizontaal ligt
    zaad = 5;
    let best = null, bestN = -1;
    for (let it = 0; it < 80; it++) {
      const a = p[(rnd() * p.length) | 0], b = p[(rnd() * p.length) | 0], c = p[(rnd() * p.length) | 0];
      const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
      let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      const l = Math.hypot(...n);
      if (l < 1e-6) continue;
      n = n.map((x) => x / l);
      if (Math.abs(n[2]) < Math.cos((20 * Math.PI) / 180)) continue; // geen muur als "grond"
      const d = -(n[0] * a[0] + n[1] * a[1] + n[2] * a[2]);
      let k = 0;
      for (const q of p) if (Math.abs(n[0] * q[0] + n[1] * q[1] + n[2] * q[2] + d) < 0.05) k++;
      if (k > bestN) { bestN = k; best = { n, d }; }
    }
    return p.map((q) => !!best && Math.abs(best.n[0] * q[0] + best.n[1] * q[1] + best.n[2] * q[2] + best.d) < 0.05);
  }
  function clusters(p, mask, tol = 0.3) { // verbonden componenten op een raster van tol meter
    const cel = new Map();
    p.forEach((q, i) => {
      if (mask[i]) return;
      const k = Math.floor(q[0] / tol) + "," + Math.floor(q[1] / tol) + "," + Math.floor(q[2] / tol);
      (cel.get(k) || cel.set(k, []).get(k)).push(i);
    });
    const label = new Int32Array(p.length).fill(-1);
    let n = 0;
    for (const [k, start] of cel) {
      if (label[start[0]] !== -1) continue;
      const stapel = [k];
      const gezien = new Set([k]);
      while (stapel.length) {
        const kk = stapel.pop();
        for (const i of cel.get(kk)) label[i] = n;
        const [x, y, z] = kk.split(",").map(Number);
        for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) for (let c = -1; c <= 1; c++) {
          const nk = x + a + "," + (y + b) + "," + (z + c);
          if (cel.has(nk) && !gezien.has(nk)) { gezien.add(nk); stapel.push(nk); }
        }
      }
      n++;
    }
    return { label, n };
  }

  let toestand;
  function verwerk() {
    const p = ui.voxel.checked ? voxel(ruw, 0.1) : ruw;
    const grond = ui.grond.checked || ui.cluster.checked ? ransac(p) : null;
    const cl = ui.cluster.checked ? clusters(p, grond) : null;
    // kaders alleen om objecten, niet om de muren
    let boxen = [];
    if (cl) {
      const bb = Array.from({ length: cl.n }, () => [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity, 0]);
      p.forEach((q, i) => {
        const l = cl.label[i]; if (l < 0) return;
        const b = bb[l];
        for (let k = 0; k < 3; k++) { b[k] = Math.min(b[k], q[k]); b[k + 3] = Math.max(b[k + 3], q[k]); }
        b[6]++;
      });
      // muurstukken (ook als een object ze in stukken knipt) raken de rand van de kamer; objecten niet
      const randX = KAMER.x - 0.3, randY = KAMER.y - 0.3;
      boxen = bb.map((b, i) => ({ b, i })).filter(({ b }) => b[6] >= 8 && b[0] > -randX && b[3] < randX && b[1] > -randY && b[4] < randY);
    }
    toestand = { p, grond, cl, boxen };
    const n = (x) => x.toLocaleString("nl-NL");
    ui.stats.innerHTML = `<span>ruwe punten <strong>${n(ruw.length)}</strong></span>` +
      (ui.voxel.checked ? `<span>na voxel-filter <strong>${n(p.length)}</strong></span>` : "") +
      (grond ? `<span>grondpunten <strong>${n(grond.filter(Boolean).length)}</strong></span>` : "") +
      (cl ? `<span>objecten <strong>${boxen.length}</strong> <small>(plus muren)</small></span>` : "");
    teken();
  }

  // ───── weergave ─────
  let yaw = -0.7, pitch = 0.55, zoom = 1;
  const PALET = ["#ffb547", "#ff6b5a", "#7dffb0", "#c38bff", "#ffd36b", "#6bc5ff", "#ff9ad5", "#b5ff6b"];
  function project(x, y, z) {
    const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
    const x1 = cy * x - sy * y, y1 = sy * x + cy * y;
    const y2 = cp * y1 - sp * (z - 1), z2 = sp * y1 + cp * (z - 1);
    const d = 22 / zoom, s = (doek.width * 0.9) / (1 + y2 / d) / 14;
    return [doek.width / 2 + x1 * s, doek.height * 0.55 - z2 * s, y2];
  }
  function teken() {
    if (!toestand) return;
    const { p, grond, cl, boxen } = toestand;
    ctx.fillStyle = "#020305"; ctx.fillRect(0, 0, doek.width, doek.height);
    const objectLabels = new Map(boxen.map(({ i }, k) => [i, PALET[k % PALET.length]]));
    for (let i = 0; i < p.length; i++) {
      const [x, y, z] = p[i];
      const [sx, sy, dz] = project(x, y, z);
      if (dz < -21 / zoom) continue;
      let kl;
      if (cl) kl = grond[i] ? "rgba(147,161,176,.25)" : objectLabels.get(cl.label[i]) || "rgba(79,214,200,.45)";
      else if (grond) kl = grond[i] ? "rgba(147,161,176,.3)" : "#4fd6c8";
      else { const t = Math.max(0, Math.min(1, z / 3)); kl = `hsl(${190 - t * 160}, 80%, ${45 + t * 15}%)`; }
      ctx.fillStyle = kl;
      ctx.fillRect(sx - 1, sy - 1, ui.voxel.checked ? 2.5 : 1.6, ui.voxel.checked ? 2.5 : 1.6);
    }
    // kaders om gevonden objecten
    ctx.lineWidth = 1.5;
    for (const { b, i } of boxen) {
      const c = objectLabels.get(i);
      const h = [[b[0], b[1]], [b[3], b[1]], [b[3], b[4]], [b[0], b[4]]];
      ctx.strokeStyle = c;
      for (const z of [b[2], b[5]]) {
        ctx.beginPath();
        h.forEach(([x, y], k) => { const [sx, sy] = project(x, y, z); k ? ctx.lineTo(sx, sy) : ctx.moveTo(sx, sy); });
        ctx.closePath(); ctx.stroke();
      }
      for (const [x, y] of h) { const a = project(x, y, b[2]), e = project(x, y, b[5]); ctx.beginPath(); ctx.moveTo(a[0], a[1]); ctx.lineTo(e[0], e[1]); ctx.stroke(); }
    }
    // sensor
    const [sx, sy] = project(SENSOR.x, SENSOR.y, SENSOR.z);
    ctx.fillStyle = "#fff"; ctx.beginPath(); ctx.arc(sx, sy, 4, 0, Math.PI * 2); ctx.fill();
  }

  // draaien met muis/vinger, zoomen met scrollwiel
  let sleep = null;
  doek.addEventListener("pointerdown", (e) => { sleep = [e.clientX, e.clientY]; doek.setPointerCapture(e.pointerId); });
  doek.addEventListener("pointermove", (e) => {
    if (!sleep) return;
    yaw -= (e.clientX - sleep[0]) * 0.008;
    pitch = Math.max(0.05, Math.min(1.45, pitch + (e.clientY - sleep[1]) * 0.006));
    sleep = [e.clientX, e.clientY];
    teken();
  });
  const los = () => (sleep = null);
  doek.addEventListener("pointerup", los);
  doek.addEventListener("pointercancel", los);
  doek.addEventListener("wheel", (e) => { e.preventDefault(); zoom = Math.max(0.6, Math.min(2.5, zoom * (e.deltaY < 0 ? 1.1 : 0.9))); teken(); }, { passive: false });
  doek.addEventListener("keydown", (e) => {
    const m = { ArrowLeft: [0.08, 0], ArrowRight: [-0.08, 0], ArrowUp: [0, -0.05], ArrowDown: [0, 0.05] }[e.key];
    if (!m) return;
    e.preventDefault(); yaw += m[0]; pitch = Math.max(0.05, Math.min(1.45, pitch + m[1])); teken();
  });
  for (const el of [ui.voxel, ui.grond, ui.cluster]) el.addEventListener("change", verwerk);
  verwerk();
}
