// WebGL2-achtergrond met vijf scènes. Eén fragment-shader tekent scène A en B en mengt ze, zodat
// wisselen tussen secties vloeiend gaat. Draait op lage resolutie (het is achtergrond) en pauzeert
// als het tabblad niet zichtbaar is. Zonder WebGL2 blijft de CSS-rasterachtergrond staan.

export const SCENES = ["raster", "waterval", "netwerk", "golven", "sterren"];
export const NAMEN = { raster: "Rasterlandschap", waterval: "RF-waterval", netwerk: "Netwerk", golven: "Oscilloscoop", sterren: "Sterrenveld" };

const VS = `#version 300 es
in vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }`;

const FS = `#version 300 es
precision highp float;
out vec4 kleur;
uniform vec2 uRes; uniform float uTijd; uniform vec2 uMuis; uniform float uScroll;
uniform int uA; uniform int uB; uniform float uMix; uniform float uDim; uniform float uPuls; uniform vec2 uPulsPos;

float h11(float x){ return fract(sin(x*127.1)*43758.5453); }
float h21(vec2 p){ p = fract(p*vec2(123.34, 456.21)); p += dot(p, p+45.32); return fract(p.x*p.y); }
vec2 h22(vec2 p){ float n = h21(p); return vec2(n, h21(p+n)); }
float ruis(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f);
  return mix(mix(h21(i), h21(i+vec2(1,0)), f.x), mix(h21(i+vec2(0,1)), h21(i+vec2(1,1)), f.x), f.y); }
float fbm(vec2 p){ float s = 0., a = .5; for (int i = 0; i < 5; i++){ s += a*ruis(p); p = p*2.03 + 7.1; a *= .5; } return s; }
vec3 amber = vec3(1., .71, .28), cyaan = vec3(.31, .84, .78);

// 0: rasterlandschap met golvend terrein en horizon
vec3 raster(vec2 uv, float t){
  vec3 c = vec3(.012, .02, .035);
  float hor = .12 + (uMuis.y - .5)*.08;
  if (uv.y < hor){
    float d = hor - uv.y;
    float z = .35/d;
    vec2 g = vec2((uv.x + (uMuis.x-.5)*.3)*z, z + t*1.2 + uScroll*3.);
    float hoogte = fbm(g*.25)*1.6;
    vec2 gg = g + vec2(0., hoogte*.6);
    vec2 f = abs(fract(gg) - .5)/fwidth(gg);
    float lijn = 1. - min(min(f.x, f.y), 1.);
    float mist = exp(-z*.09);
    c += cyaan*lijn*mist*(.35 + .65*hoogte*.6);
    c += amber*.04*mist*hoogte;
  } else {
    float s = step(.996, h21(floor(uv*vec2(420., 260.))));
    c += vec3(s)*.5*(uv.y - hor);
  }
  c += amber*.35*exp(-abs(uv.y - hor)*28.)*(1. - abs(uv.x)*.5);
  return c;
}

// 1: RF-waterval: ruisvloer, vaste draaggolven en FSK-uitzendingen die naar beneden schuiven
vec3 inferno(float x){ x = clamp(x, 0., 1.);
  return clamp(vec3(1.6*x - .1, 1.8*x*x - .15, .55*sin(x*3.4) + .2*x*x*x), 0., 1.); }
vec3 waterval(vec2 uv, float t){
  float f = uv.x*.5 + .5;               // frequentie 0..1
  float r = uv.y*14. + t*5. + uScroll*20.;  // tijdrij
  float rij = floor(r);
  float v = ruis(vec2(f*260., rij*.8))*.18 + .05;
  for (int i = 0; i < 6; i++){
    float fi = float(i);
    float x = .1 + h11(fi*3.1)*.8;
    float aan = step(.35, ruis(vec2(fi*9., rij*.06)));
    if (i < 2){ // FSK: twee tonen die om en om oplichten
      float bit = step(.5, h21(vec2(fi, floor(r*3.))));
      float dev = .018;
      v += aan*(exp(-pow((f - x + dev)*190., 2.))*bit + exp(-pow((f - x - dev)*190., 2.))*(1. - bit))*.8;
    } else {
      v += aan*exp(-pow((f - x)*(260. + 200.*fi), 2.))*(.35 + .3*h11(fi));
    }
  }
  v += exp(-pow((f - uMuis.x)*120., 2.))*.25; // de "afstemming" volgt de muis
  vec3 c = inferno(v*.95);
  c *= .55 + .45*smoothstep(0., .6, fract(r));
  return c*.8;
}

// 2: netwerk: knooppunten met verbindingen en pakketjes die eroverheen reizen
float lijnstuk(vec2 p, vec2 a, vec2 b, out float h){ vec2 pa = p - a, ba = b - a;
  h = clamp(dot(pa, ba)/dot(ba, ba), 0., 1.); return length(pa - ba*h); }
vec3 netwerk(vec2 uv, float t){
  vec3 c = vec3(.01, .015, .025);
  vec2 p = uv*4.2 + vec2(t*.05, uScroll*2.);
  p += (uMuis - .5)*.6;
  vec2 cel = floor(p);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++){
    vec2 id = cel + vec2(x, y);
    vec2 a = id + .5 + .38*sin(h22(id)*6.28 + t*.3);
    float d = length(p - a);
    c += cyaan*.012/(d*d + .002)*.08;
    for (int k = 0; k < 2; k++){
      vec2 jd = id + (k == 0 ? vec2(1, 0) : vec2(0, 1));
      vec2 b = jd + .5 + .38*sin(h22(jd)*6.28 + t*.3);
      float h; float dl = lijnstuk(p, a, b, h);
      float sterkte = smoothstep(1.6, .6, length(b - a));
      c += cyaan*.0018/(dl + .004)*sterkte*.6;
      float fase = fract(t*.25 + h21(id + float(k)*7.));
      float pk = length(p - mix(a, b, fase));
      c += amber*.0025/(pk*pk + .0008)*sterkte*.1;
    }
  }
  return c;
}

// 3: oscilloscoop: fosforsporen
vec3 golven(vec2 uv, float t){
  vec3 c = vec3(.008, .016, .012);
  vec2 g = abs(fract(uv*vec2(5., 4.)) - .5)/fwidth(uv*vec2(5., 4.));
  c += vec3(.02, .05, .04)*(1. - min(min(g.x, g.y), 1.));
  for (int i = 0; i < 4; i++){
    float fi = float(i);
    float y = .18*sin(uv.x*(3. + fi*1.7) + t*(.8 + fi*.3) + uScroll*4.) * cos(uv.x*.9 - t*.2 + fi)
            + .05*sin(uv.x*(19. + fi*5.) - t*2.5)*(uMuis.y) + (fi - 1.5)*.22;
    float d = abs(uv.y - y);
    vec3 k = mix(vec3(.3, 1., .55), amber, fi/3.);
    c += k*(.0025/(d + .003))*.35;
  }
  return c;
}

// 4: sterrenveld met nevel
vec3 sterren(vec2 uv, float t){
  vec2 p = uv + (uMuis - .5)*.08 + vec2(0., uScroll*.3);
  float n = fbm(p*1.6 + vec2(t*.01, 0.));
  vec3 c = vec3(.006, .008, .02) + mix(cyaan*.05, amber*.06, fbm(p*2.3 + 4.))*smoothstep(.45, .85, n);
  for (int l = 0; l < 3; l++){
    float fl = float(l);
    vec2 q = p*(30. + fl*25.) + vec2(t*(.2 + fl*.15), 0.);
    vec2 id = floor(q);
    vec2 o = h22(id) - .5;
    float d = length(fract(q) - .5 - o*.7);
    float glans = step(.92, h21(id + fl*11.));
    c += vec3(.9, .95, 1.)*glans*.0035/(d*d + .002)*(.6 + .4*sin(t*2. + h21(id)*20.));
  }
  return c;
}

vec3 scene(int i, vec2 uv, float t){
  if (i == 0) return raster(uv, t);
  if (i == 1) return waterval(uv, t);
  if (i == 2) return netwerk(uv, t);
  if (i == 3) return golven(uv, t);
  return sterren(uv, t);
}

void main(){
  vec2 uv = (gl_FragCoord.xy*2. - uRes)/uRes.y;
  vec3 c = scene(uA, uv, uTijd);
  if (uMix > 0.) c = mix(c, scene(uB, uv, uTijd), uMix);
  if (uPuls > 0.){ // klik in de showcase: een ring
    float d = length(uv - uPulsPos);
    c += amber*uPuls*exp(-pow((d - (1. - uPuls)*1.4)*14., 2.))*.6;
  }
  vec2 v = gl_FragCoord.xy/uRes - .5;
  c *= 1. - dot(v, v)*1.1;
  c *= uDim;
  kleur = vec4(pow(c, vec3(.9)), 1.);
}`;

export function maakEffecten(canvas) {
  const gl = canvas.getContext("webgl2", { antialias: false, alpha: false, powerPreference: "low-power" });
  if (!gl) return null;
  const maak = (soort, src) => {
    const s = gl.createShader(soort);
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
    return s;
  };
  const prog = gl.createProgram();
  gl.attachShader(prog, maak(gl.VERTEX_SHADER, VS));
  gl.attachShader(prog, maak(gl.FRAGMENT_SHADER, FS));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog));
  gl.useProgram(prog);
  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const loc = gl.getAttribLocation(prog, "p");
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
  const u = {};
  for (const n of ["uRes", "uTijd", "uMuis", "uScroll", "uA", "uB", "uMix", "uDim", "uPuls", "uPulsPos"]) u[n] = gl.getUniformLocation(prog, n);

  const rustig = matchMedia("(prefers-reduced-motion: reduce)");
  const st = {
    huidig: 0, doel: 0, mix: 0, dim: 0.62, doelDim: 0.62, schaal: 0.5, maxSchaal: 0.5,
    muis: [0.5, 0.5], muisDoel: [0.5, 0.5], puls: 0, pulsPos: [0, 0],
    tijd: 0, fps: 0, frames: 0, fpsKlok: 0, actief: true, laatste: 0,
  };
  const info = { renderer: "onbekend", resolutie: "", get fps() { return st.fps; }, get scene() { return SCENES[st.mix > 0.5 ? st.doel : st.huidig]; } };
  const dbg = gl.getExtension("WEBGL_debug_renderer_info");
  info.renderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);

  function maat() {
    const dpr = Math.min(devicePixelRatio || 1, 2);
    const w = Math.max(1, Math.round(innerWidth * dpr * st.schaal));
    const h = Math.max(1, Math.round(innerHeight * dpr * st.schaal));
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    info.resolutie = `${w}×${h} (${Math.round(st.schaal * 100)}%)`;
    gl.viewport(0, 0, w, h);
  }
  addEventListener("resize", () => { maat(); if (rustig.matches) teken(); });
  addEventListener("pointermove", (e) => { st.muisDoel = [e.clientX / innerWidth, 1 - e.clientY / innerHeight]; }, { passive: true });

  function teken() {
    gl.uniform2f(u.uRes, canvas.width, canvas.height);
    gl.uniform1f(u.uTijd, st.tijd);
    gl.uniform2f(u.uMuis, st.muis[0], st.muis[1]);
    gl.uniform1f(u.uScroll, rustig.matches ? 0 : scrollY / 1000);
    gl.uniform1i(u.uA, st.huidig);
    gl.uniform1i(u.uB, st.doel);
    gl.uniform1f(u.uMix, st.mix);
    gl.uniform1f(u.uDim, st.dim);
    gl.uniform1f(u.uPuls, st.puls);
    gl.uniform2f(u.uPulsPos, st.pulsPos[0], st.pulsPos[1]);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  function lus(nu) {
    if (!st.actief) return;
    requestAnimationFrame(lus);
    const dt = Math.min(0.1, (nu - (st.laatste || nu)) / 1000);
    st.laatste = nu;
    if (rustig.matches) return;
    st.tijd += dt;
    for (let i = 0; i < 2; i++) st.muis[i] += (st.muisDoel[i] - st.muis[i]) * (1 - Math.exp(-dt * 3));
    st.dim += (st.doelDim - st.dim) * (1 - Math.exp(-dt * 3));
    if (st.doel !== st.huidig) {
      st.mix = Math.min(1, st.mix + dt / 1.1);
      if (st.mix >= 1) { st.huidig = st.doel; st.mix = 0; }
    }
    if (st.puls > 0) st.puls = Math.max(0, st.puls - dt / 1.6);
    teken();
    // fps meten en resolutie bijstellen als het apparaat het niet bijhoudt
    st.frames++;
    st.fpsKlok += dt;
    if (st.fpsKlok >= 1) {
      st.fps = Math.round(st.frames / st.fpsKlok);
      st.frames = 0; st.fpsKlok = 0;
      if (st.fps < 40 && st.schaal > 0.3) { st.schaal = Math.max(0.3, st.schaal - 0.1); maat(); }
      else if (st.fps > 58 && st.schaal < st.maxSchaal) { st.schaal = Math.min(st.maxSchaal, st.schaal + 0.05); maat(); }
    }
  }

  document.addEventListener("visibilitychange", () => {
    st.actief = !document.hidden;
    if (st.actief) { st.laatste = 0; requestAnimationFrame(lus); }
  });

  maat();
  st.tijd = 12.3;
  teken();
  requestAnimationFrame(lus);
  canvas.addEventListener("webglcontextlost", (e) => { e.preventDefault(); st.actief = false; document.body.classList.remove("effect-aan"); });

  return {
    info,
    /// Naar een scène overvloeien (naam of index).
    naar(scene) {
      const i = typeof scene === "number" ? scene : SCENES.indexOf(scene);
      if (i < 0) return;
      if (st.mix > 0 && i === st.huidig) { st.doel = st.huidig; st.mix = 0; }
      if (i === st.doel) return;
      if (st.mix > 0) { st.huidig = st.doel; st.mix = 0; }
      st.doel = i;
      if (rustig.matches) { st.huidig = i; teken(); }
    },
    get index() { return st.doel; },
    /// Showcase: helderder en op hogere resolutie.
    showcase(aan) {
      st.doelDim = aan ? 1 : 0.62;
      st.maxSchaal = aan ? 0.8 : 0.5;
      if (rustig.matches) { st.dim = st.doelDim; teken(); }
    },
    puls(x, y) {
      st.puls = 1;
      st.pulsPos = [((x * 2 - innerWidth) / innerHeight), (((innerHeight - y) * 2 - innerHeight) / innerHeight)];
    },
  };
}
