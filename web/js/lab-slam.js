// Lab robotica, deel 1: 2D-lidar en SLAM. Een robot rijdt een rondje door een plattegrond. Links de werkelijkheid,
// rechts wat de robot zelf weet: zijn geschatte route en de kaart (occupancy grid) die hij daarmee opbouwt.
// Positieschatting: wielodometrie (met instelbare fout), optioneel gecorrigeerd met scan matching (ICP) tegen de kaart.

const $ = (id) => document.getElementById(id);
const echt = $("slam-echt"), kaartDoek = $("slam-kaart");
if (echt && kaartDoek) {
  const ce = echt.getContext("2d"), ck = kaartDoek.getContext("2d");
  const W = 20, H = 12, PX = 30; // wereld in meters, 30 px per meter
  const ui = {
    speel: $("slam-speel"), reset: $("slam-reset"), odo: $("slam-odo"), odoUit: $("slam-odo-uit"),
    ruis: $("slam-ruis"), ruisUit: $("slam-ruis-uit"), icp: $("slam-icp"), snel: $("slam-snel"), stats: $("slam-stats"),
  };

  // ───── wereld ─────
  const muren = [
    [0, 0, 20, 0], [20, 0, 20, 12], [20, 12, 0, 12], [0, 12, 0, 0],
    [8, 0, 8, 4.5], [8, 6.5, 8, 12], // muur met deur
    [8, 7, 13, 7], [15, 7, 20, 7], // muur met deur
    [14, 0, 14, 3],
    ...rechthoek(3, 8.5, 5, 10), ...rechthoek(16, 2, 17.5, 3.2), ...rechthoek(10.5, 9.2, 12, 9.8),
  ];
  const pilaren = [[4, 3, 0.35], [11, 3.5, 0.3], [17, 9.5, 0.4], [18.6, 4.8, 0.25]];
  const route = [[1.5, 1.5], [6.5, 1.5], [6.5, 5.5], [10, 5.5], [10, 1.5], [12.5, 1.5], [12.5, 5.5], [14, 5.5], [14, 8.5],
    [18.8, 8.5], [18.8, 11], [9.5, 11], [9.5, 8.5], [14, 8.5], [14, 5.5], [6.5, 5.5], [6.5, 11], [1.5, 11], [1.5, 1.5]];
  function rechthoek(x1, y1, x2, y2) { return [[x1, y1, x2, y1], [x2, y1, x2, y2], [x2, y2, x1, y2], [x1, y2, x1, y1]]; }

  // ───── lidar ─────
  const STRALEN = 180, BEREIK = 10;
  function straal(x, y, a) {
    const dx = Math.cos(a), dy = Math.sin(a);
    let best = BEREIK;
    for (const [x1, y1, x2, y2] of muren) {
      const ex = x2 - x1, ey = y2 - y1;
      const den = dx * ey - dy * ex;
      if (Math.abs(den) < 1e-9) continue;
      const t = ((x1 - x) * ey - (y1 - y) * ex) / den;
      const u = ((x1 - x) * dy - (y1 - y) * dx) / den;
      if (t > 0 && t < best && u >= 0 && u <= 1) best = t;
    }
    for (const [cx, cy, r] of pilaren) {
      const fx = x - cx, fy = y - cy;
      const b = fx * dx + fy * dy, c = fx * fx + fy * fy - r * r, d = b * b - c;
      if (d >= 0) { const t = -b - Math.sqrt(d); if (t > 0 && t < best) best = t; }
    }
    return best;
  }
  // scan in robotcoördinaten; alleen echte treffers (niet "max bereik")
  function scan(p, sigma) {
    const pts = [], stralen = [];
    for (let i = 0; i < STRALEN; i++) {
      const a = (i / STRALEN) * Math.PI * 2;
      let r = straal(p.x, p.y, p.th + a);
      const raak = r < BEREIK;
      if (raak) r += gauss() * sigma;
      stralen.push([a, r, raak]);
      if (raak) pts.push({ x: r * Math.cos(a), y: r * Math.sin(a) });
    }
    return { pts, stralen };
  }

  // ───── hulpjes ─────
  let zaad = 1;
  const rnd = () => ((zaad = (zaad * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
  const gauss = () => { const u = rnd() || 1e-9, v = rnd(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v); };
  const hoekNorm = (a) => Math.atan2(Math.sin(a), Math.cos(a));
  const naarWereld = (p, q) => ({ x: p.x + Math.cos(p.th) * q.x - Math.sin(p.th) * q.y, y: p.y + Math.sin(p.th) * q.x + Math.cos(p.th) * q.y });

  // ───── kaart: puntenraster voor ICP + occupancy grid voor weergave ─────
  const CEL = 0.1, GW = W / CEL, GH = H / CEL;
  let punten, logodds, echtSpoor, schatSpoor, echtPose, schatPose, doelIdx, laatsteScan, laatsteICP;
  const sleutel = (x, y) => Math.floor(x / CEL) + "," + Math.floor(y / CEL);

  function reset() {
    zaad = 7;
    punten = new Map();
    logodds = new Float32Array(GW * GH);
    echtPose = { x: 1.5, y: 1.5, th: 0 };
    schatPose = { ...echtPose };
    echtSpoor = [[echtPose.x, echtPose.y]];
    schatSpoor = [[schatPose.x, schatPose.y]];
    doelIdx = 1;
    laatsteICP = null;
    const s = scan(echtPose, ruis());
    laatsteScan = s;
    voegToe(s, schatPose);
  }

  function voegToe(s, p) {
    for (const q of s.pts) {
      const w = naarWereld(p, q);
      const k = sleutel(w.x, w.y);
      if (!punten.has(k)) punten.set(k, w);
    }
    // occupancy grid: vrij langs de straal, bezet op het eindpunt (log-odds)
    const cx = Math.floor(p.x / CEL), cy = Math.floor(p.y / CEL);
    for (let i = 0; i < s.stralen.length; i += 2) {
      const [a, r, raak] = s.stralen[i];
      const ex = p.x + Math.cos(p.th + a) * r, ey = p.y + Math.sin(p.th + a) * r;
      lijn(cx, cy, Math.floor(ex / CEL), Math.floor(ey / CEL), raak);
    }
  }
  function zet(x, y, d) {
    if (x < 0 || y < 0 || x >= GW || y >= GH) return;
    const i = y * GW + x;
    logodds[i] = Math.max(-4, Math.min(4, logodds[i] + d));
  }
  function lijn(x0, y0, x1, y1, raak) { // Bresenham
    const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
    let err = dx + dy;
    for (;;) {
      if (x0 === x1 && y0 === y1) break;
      zet(x0, y0, -0.4);
      const e2 = 2 * err;
      if (e2 >= dy) { err += dy; x0 += sx; }
      if (e2 <= dx) { err += dx; y0 += sy; }
    }
    if (raak) zet(x1, y1, 0.9);
  }

  // ───── ICP: scan tegen kaart, punt-op-punt, gesloten 2D-oplossing ─────
  function dichtstbij(w, maxD) {
    const gx = Math.floor(w.x / CEL), gy = Math.floor(w.y / CEL), n = Math.ceil(maxD / CEL);
    let best = null, bd = maxD * maxD;
    for (let i = -n; i <= n; i++) for (let j = -n; j <= n; j++) {
      const m = punten.get(gx + i + "," + (gy + j));
      if (!m) continue;
      const d = (m.x - w.x) ** 2 + (m.y - w.y) ** 2;
      if (d < bd) { bd = d; best = m; }
    }
    return best;
  }
  function icp(pts, gok) {
    let p = { ...gok }, paren = 0;
    for (let it = 0; it < 10; it++) {
      const maxD = it < 4 ? 0.35 : 0.2;
      let sx = 0, sy = 0, mx = 0, my = 0;
      const ps = [];
      for (let i = 0; i < pts.length; i += 2) {
        const w = naarWereld(p, pts[i]);
        const m = dichtstbij(w, maxD);
        if (m) { ps.push([w, m]); sx += w.x; sy += w.y; mx += m.x; my += m.y; }
      }
      paren = ps.length;
      if (paren < 25) return null;
      sx /= paren; sy /= paren; mx /= paren; my /= paren;
      let sxx = 0, sxy = 0, syx = 0, syy = 0;
      for (const [w, m] of ps) {
        const ax = w.x - sx, ay = w.y - sy, bx = m.x - mx, by = m.y - my;
        sxx += ax * bx; sxy += ax * by; syx += ay * bx; syy += ay * by;
      }
      const dth = Math.atan2(sxy - syx, sxx + syy);
      const c = Math.cos(dth), s = Math.sin(dth);
      // draai om het zwaartepunt van de scan, schuif naar dat van de kaart
      const nx = c * (p.x - sx) - s * (p.y - sy) + mx, ny = s * (p.x - sx) + c * (p.y - sy) + my;
      const klein = Math.hypot(nx - p.x, ny - p.y) < 1e-4 && Math.abs(dth) < 1e-5;
      p = { x: nx, y: ny, th: hoekNorm(p.th + dth) };
      if (klein) break;
    }
    return { pose: p, paren };
  }

  // ───── simulatie ─────
  const DT = 0.1, V = 0.8, OMAX = 1.6;
  const ruis = () => +ui.ruis.value / 100;
  function tik() {
    const [wx, wy] = route[doelIdx];
    const dx = wx - echtPose.x, dy = wy - echtPose.y;
    if (Math.hypot(dx, dy) < 0.25) { doelIdx = (doelIdx + 1) % route.length; return; }
    const fout = hoekNorm(Math.atan2(dy, dx) - echtPose.th);
    const om = Math.max(-OMAX, Math.min(OMAX, fout * 3));
    const v = Math.abs(fout) > 0.6 ? 0.1 : V;
    // werkelijke beweging
    const ds = v * DT, dth = om * DT;
    echtPose = { x: echtPose.x + Math.cos(echtPose.th + dth / 2) * ds, y: echtPose.y + Math.sin(echtPose.th + dth / 2) * ds, th: hoekNorm(echtPose.th + dth) };
    echtSpoor.push([echtPose.x, echtPose.y]);
    // wat de wielencoders denken: schaalfout, ruis en een kleine scheefloop
    const k = +ui.odo.value / 100;
    const mds = ds * (1 + 0.04 * k + gauss() * 0.04 * k);
    const mdth = dth + gauss() * 0.006 * k + 0.02 * k * ds;
    const gok = { x: schatPose.x + Math.cos(schatPose.th + mdth / 2) * mds, y: schatPose.y + Math.sin(schatPose.th + mdth / 2) * mds, th: hoekNorm(schatPose.th + mdth) };
    const s = scan(echtPose, ruis());
    laatsteScan = s;
    laatsteICP = null;
    schatPose = gok;
    if (ui.icp.checked) {
      const r = icp(s.pts, gok);
      if (r) { schatPose = r.pose; laatsteICP = r.paren; }
    }
    schatSpoor.push([schatPose.x, schatPose.y]);
    voegToe(s, schatPose);
  }

  // ───── tekenen ─────
  const X = (x) => x * PX, Y = (y) => (H - y) * PX;
  function robot(c, p, kleur) {
    c.save();
    c.translate(X(p.x), Y(p.y));
    c.rotate(-p.th);
    c.beginPath(); c.moveTo(11, 0); c.lineTo(-7, 7); c.lineTo(-7, -7); c.closePath();
    c.fillStyle = kleur; c.fill();
    c.restore();
  }
  function spoor(c, s, kleur, streep) {
    c.save();
    c.strokeStyle = kleur; c.lineWidth = 1.5; if (streep) c.setLineDash([4, 4]);
    c.beginPath();
    s.forEach(([x, y], i) => (i ? c.lineTo(X(x), Y(y)) : c.moveTo(X(x), Y(y))));
    c.stroke();
    c.restore();
  }
  const raster = document.createElement("canvas");
  raster.width = GW; raster.height = GH;
  const rc = raster.getContext("2d"), beeld = rc.createImageData(GW, GH);

  function teken() {
    // links: werkelijkheid
    ce.fillStyle = "#020305"; ce.fillRect(0, 0, echt.width, echt.height);
    ce.strokeStyle = "#93a1b0"; ce.lineWidth = 3; ce.lineCap = "round";
    for (const [x1, y1, x2, y2] of muren) { ce.beginPath(); ce.moveTo(X(x1), Y(y1)); ce.lineTo(X(x2), Y(y2)); ce.stroke(); }
    ce.fillStyle = "#93a1b0";
    for (const [x, y, r] of pilaren) { ce.beginPath(); ce.arc(X(x), Y(y), r * PX, 0, Math.PI * 2); ce.fill(); }
    if (laatsteScan) {
      ce.strokeStyle = "rgba(79,214,200,.12)"; ce.lineWidth = 1;
      for (let i = 0; i < laatsteScan.stralen.length; i += 3) {
        const [a, r] = laatsteScan.stralen[i];
        ce.beginPath(); ce.moveTo(X(echtPose.x), Y(echtPose.y));
        ce.lineTo(X(echtPose.x + Math.cos(echtPose.th + a) * r), Y(echtPose.y + Math.sin(echtPose.th + a) * r)); ce.stroke();
      }
      ce.fillStyle = "#4fd6c8";
      for (const q of laatsteScan.pts) { const w = naarWereld(echtPose, q); ce.fillRect(X(w.x) - 1.5, Y(w.y) - 1.5, 3, 3); }
    }
    spoor(ce, echtSpoor, "rgba(255,255,255,.35)");
    robot(ce, echtPose, "#fff");

    // rechts: de kaart van de robot
    const d = beeld.data;
    for (let y = 0; y < GH; y++) for (let x = 0; x < GW; x++) {
      const l = logodds[y * GW + x], i = ((GH - 1 - y) * GW + x) * 4;
      if (l === 0) { d[i] = 4; d[i + 1] = 6; d[i + 2] = 10; }
      else if (l < 0) { const g = 16 + Math.min(1, -l / 4) * 22; d[i] = g; d[i + 1] = g + 6; d[i + 2] = g + 12; }
      else { const t = Math.min(1, l / 3); d[i] = 40 + t * 39; d[i + 1] = 60 + t * 154; d[i + 2] = 70 + t * 130; }
      d[i + 3] = 255;
    }
    rc.putImageData(beeld, 0, 0);
    ck.imageSmoothingEnabled = false;
    ck.drawImage(raster, 0, 0, kaartDoek.width, kaartDoek.height);
    spoor(ck, echtSpoor, "rgba(255,255,255,.4)", true);
    spoor(ck, schatSpoor, "#ffb547");
    robot(ck, schatPose, "#ffb547");

    const fout = Math.hypot(schatPose.x - echtPose.x, schatPose.y - echtPose.y);
    const hf = Math.abs(hoekNorm(schatPose.th - echtPose.th)) * 180 / Math.PI;
    const nl = (n, d = 2) => n.toFixed(d).replace(".", ",");
    ui.stats.innerHTML = `<span>positiefout <strong>${nl(fout)} m</strong></span><span>hoekfout <strong>${nl(hf, 1)}°</strong></span>` +
      `<span>scan matching: <strong>${ui.icp.checked ? (laatsteICP ? laatsteICP + " paren" : "te weinig paren") : "uit"}</strong></span><span>kaartpunten <strong>${punten.size}</strong></span>`;
  }

  // rijdt als hij in beeld is en niet gepauzeerd; bij "minder beweging" pas na een klik op Rijden
  let pauze = matchMedia("(prefers-reduced-motion: reduce)").matches, zichtbaar = false, vorige = 0, opgespaard = 0;
  function frame(t) {
    if (zichtbaar && !pauze) {
      opgespaard += Math.min(0.25, (t - vorige) / 1000) * +ui.snel.value;
      while (opgespaard >= DT) { tik(); opgespaard -= DT; }
      teken();
    }
    vorige = t;
    requestAnimationFrame(frame);
  }
  const knop = () => (ui.speel.textContent = pauze ? "Rijden" : "Pauze");
  ui.speel.addEventListener("click", () => { pauze = !pauze; knop(); });
  ui.reset.addEventListener("click", () => { reset(); teken(); });
  ui.odo.addEventListener("input", () => (ui.odoUit.textContent = ui.odo.value + " %"));
  ui.ruis.addEventListener("input", () => (ui.ruisUit.textContent = ui.ruis.value + " cm"));
  ui.icp.addEventListener("change", () => { reset(); teken(); });
  // alleen rekenen als het in beeld is
  new IntersectionObserver(([e]) => (zichtbaar = e.isIntersecting)).observe(echt);

  echt.width = kaartDoek.width = W * PX;
  echt.height = kaartDoek.height = H * PX;
  reset();
  knop();
  teken();
  requestAnimationFrame((t) => { vorige = t; frame(t); });
}
