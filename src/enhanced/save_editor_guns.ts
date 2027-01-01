// GarlicTransfer Enhanced 0.7.4: the weapons of the Workshop page, in 3D.
//
// Our own shapes, made of boxes, tubes and cut profiles: each weapon has its
// outline, and each place for a part (sight, muzzle, magazine...) shows the part
// that is on it. They are not the models of the game.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorGuns = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const cars = root?.GarlicSaveEditorCars || require('./save_editor_cars.js');
  // What a surface is made of: the painter of the vehicles knows them.
  const [GLASS, METAL, RED, BLACK, STEEL, WOOD, GRIP, CHOSEN] = [1, 13, 5, 14, 9, 10, 11, 12];
  const { min, max, hypot, cos, sin, PI } = Math;

  // Function = Builder
  // x goes to the muzzle, y up, z to the right. One unit is ten centimetres.
  function builder() {
    const mesh = cars.mesh();
    const spots: Record<string, number[]> = {};
    let forced = 0;
    const kindOf = kind => forced || kind;
    // A cut plate with its edges broken, as milled steel. The outline turns around its middle.
    function plate(outline, half, kind, edge = 0.03, side = 0) {
      const made = kindOf(kind);
      const middle = [0, 1].map(part => outline.reduce((sum, point) => sum + point[part], 0) / outline.length);
      const turned = outline.reduce((sum, [x, y], index) => { const [next, high] = outline[(index + 1) % outline.length]; return sum + x * high - next * y; }, 0) > 0 ? outline : [...outline].reverse();
      const inner = turned.map(([x, y]) => { const far = hypot(x - middle[0], y - middle[1]) || 1; const keep = max(0, 1 - edge / far); return [middle[0] + (x - middle[0]) * keep, middle[1] + (y - middle[1]) * keep]; });
      turned.forEach((point, index) => {
        const after = (index + 1) % turned.length;
        const [a, b, c, d] = [point, turned[after], inner[index], inner[after]];
        const at = (spot: number[], z) => [spot[0], spot[1], side + z];
        mesh.quad(at(a, half - edge), at(b, half - edge), at(b, edge - half), at(a, edge - half), made);
        for (const way of [1, -1]) {
          const [near, far] = [way * (half - edge), way * half];
          const faces = [[at(a, near), at(c, far), at(d, far), at(b, near)], [at(c, far), at(middle, far), at(middle, far), at(d, far)]];
          for (const face of faces) { const [p, q, r, s] = way > 0 ? [...face].reverse() : face; mesh.quad(p, q, r, s, made); }
        }
      });
    }
    const bar = (from, to, low, high, half, kind, edge = 0.03, side = 0) => plate([[from, low], [to, low], [to, high], [from, high]], half, kind, edge, side);
    const tube = (from, to, y, radius, kind, end = radius, z = 0, sides = 22) => mesh.tube([from, y, z], [to, y, z], radius, kindOf(kind), end, sides);
    const rod = (from, to, radius, kind, end = radius) => mesh.tube(from, to, radius, kindOf(kind), end, 14);
    const ball = (center, size, kind) => mesh.ellipsoid(center, size, kindOf(kind));
    const ring = (x, y, radius, thick, kind) => { for (let part = 0; part < 20; part += 1) { const [a, b] = [part, part + 1].map(at => (at / 20) * 2 * PI); rod([x + radius * cos(a), y + radius * sin(a), 0], [x + radius * cos(b), y + radius * sin(b), 0], thick, kind); } };
    return { plate, bar, tube, rod, ball, ring, spots, paint: (kind, work) => { forced = kind; work(); forced = 0; }, mesh };
  }

  // ── The parts ──

  // Function = Red Dot
  function redDot(gun, x, y) {
    gun.bar(x - 0.3, x + 0.3, y, y + 0.09, 0.15, BLACK, 0.02);
    gun.plate([[x - 0.12, y + 0.09], [x + 0.24, y + 0.09], [x + 0.28, y + 0.5], [x + 0.06, y + 0.5]], 0.025, BLACK, 0.01, 0.145);
    gun.plate([[x - 0.12, y + 0.09], [x + 0.24, y + 0.09], [x + 0.28, y + 0.5], [x + 0.06, y + 0.5]], 0.025, BLACK, 0.01, -0.145);
    gun.bar(x + 0.05, x + 0.3, y + 0.46, y + 0.53, 0.17, BLACK, 0.02);
    gun.plate([[x + 0.15, y + 0.1], [x + 0.17, y + 0.1], [x + 0.21, y + 0.46], [x + 0.19, y + 0.46]], 0.12, GLASS, 0.004);
    gun.ball([x - 0.08, y + 0.13, 0], [0.03, 0.03, 0.03], RED);
  }

  // Function = Scope
  function scope(gun, x, y, long = 2.5, chrome = false) {
    const body = chrome ? METAL : BLACK;
    gun.tube(x - long / 2 + 0.4, x + long / 2 - 0.6, y + 0.32, 0.13, body);
    gun.tube(x + long / 2 - 0.62, x + long / 2 - 0.3, y + 0.32, 0.13, body, 0.24);
    gun.tube(x + long / 2 - 0.3, x + long / 2, y + 0.32, 0.24, body);
    gun.tube(x - long / 2, x - long / 2 + 0.42, y + 0.32, 0.2, body, 0.18);
    gun.tube(x + long / 2 - 0.02, x + long / 2 + 0.01, y + 0.32, 0.2, GLASS);
    gun.tube(x - long / 2 - 0.01, x - long / 2 + 0.02, y + 0.32, 0.16, GLASS);
    gun.rod([x, y + 0.42, 0], [x, y + 0.62, 0], 0.1, body); gun.rod([x, y + 0.32, 0.1], [x, y + 0.32, 0.3], 0.1, body);
    for (const at of [x - long * 0.2, x + long * 0.17]) gun.bar(at - 0.1, at + 0.1, y, y + 0.44, 0.17, body, 0.03);
  }

  // Function = Charm
  function charm(gun, [x, y]: any, code = '') {
    gun.rod([x, y, 0], [x, y - 0.34, 0.02], 0.014, BLACK); gun.ring(x, y - 0.38, 0.05, 0.014, METAL);
    const at = y - 0.62;
    if (/70[45]/.test(code)) gun.plate([[x - 0.17, at + 0.15], [x, at + 0.2], [x + 0.17, at + 0.15], [x + 0.14, at - 0.1], [x, at - 0.22], [x - 0.14, at - 0.1]], 0.035, /705/.test(code) ? 8 : METAL, 0.02);
    else if (/706/.test(code)) { for (const side of [-0.1, 0.1]) gun.plate([[x + side - 0.08, at + 0.05], [x + side + 0.08, at + 0.05], [x + side + 0.06, at - 0.07], [x + side - 0.06, at - 0.07]], 0.03, GLASS, 0.01); gun.rod([x - 0.05, at, 0], [x + 0.05, at, 0], 0.015, BLACK); }
    else if (/702/.test(code)) { gun.rod([x, at + 0.14, 0], [x, at - 0.16, 0], 0.09, WOOD, 0.12); gun.rod([x, at + 0.2, 0], [x, at + 0.12, 0], 0.04, METAL); }
    else { gun.ball([x, at - 0.05, 0], [0.13, 0.15, 0.11], /703/.test(code) ? WOOD : BLACK); gun.ball([x, at + 0.13, 0], [0.1, 0.09, 0.09], /703/.test(code) ? WOOD : BLACK); for (const side of [-0.08, 0.08]) gun.ball([x + side, at + 0.21, 0], [0.04, 0.04, 0.03], /703/.test(code) ? WOOD : BLACK); }
  }

  // ── The weapons ──

  // Function = Pistol
  function pistol(gun, on, { long = 2.05, slide = METAL, frame = STEEL, high = 0.34, grip = 1.18, magazine = 0.06, suppressed = false, rail = true, lean = 0.33 } = {}) {
    const top = 1.55;
    const front = long - 0.62;
    gun.plate([[-0.62, top - high], [front, top - high], [front, top - 0.05], [front - 0.08, top], [-0.5, top], [-0.62, top - 0.08]], 0.145, slide, 0.035);
    for (let cut = 0; cut < 6; cut += 1) for (const side of [0.143, -0.143]) gun.plate([[-0.5 + cut * 0.065, top - high + 0.05], [-0.475 + cut * 0.065, top - high + 0.05], [-0.445 + cut * 0.065, top - 0.06], [-0.47 + cut * 0.065, top - 0.06]], 0.008, BLACK, 0.002, side);
    gun.plate([[0.22, top - 0.14], [0.62, top - 0.14], [0.62, top + 0.005], [0.22, top + 0.005]], 0.11, BLACK, 0.01);
    gun.tube(front - 0.02, front + 0.07, top - high * 0.45, 0.085, BLACK);
    gun.plate([[-0.56, top - high - 0.2], [front - 0.03, top - high - 0.19], [front - 0.03, top - high], [-0.6, top - high]], 0.13, frame, 0.03);
    if (rail) for (let cut = 0; cut < 4; cut += 1) gun.bar(0.72 + cut * 0.14, 0.79 + cut * 0.14, top - high - 0.25, top - high - 0.18, 0.11, frame, 0.01);
    const foot = [-0.36 - grip * lean, top - high - 0.16 - grip];
    gun.plate([[-0.66, top - high - 0.02], [0.03, top - high - 0.16], [0.03 - grip * lean * 0.9, foot[1]], [foot[0] - 0.14, foot[1] + 0.02], [-0.56, top - high - 0.35]], 0.15, GRIP, 0.05);
    gun.plate([[0.0, top - high - 0.17], [0.62, top - high - 0.17], [0.62, top - high - 0.25], [0.52, top - high - 0.55], [0.44, top - high - 0.6], [0.04, top - high - 0.6], [0.0, top - high - 0.53], [0.4, top - high - 0.53], [0.47, top - high - 0.48], [0.55, top - high - 0.25], [0.0, top - high - 0.25]].slice(0, 5), 0.02, frame, 0.005);
    gun.bar(0.02, 0.46, top - high - 0.6, top - high - 0.54, 0.06, frame, 0.02);
    gun.plate([[0.2, top - high - 0.2], [0.28, top - high - 0.2], [0.25, top - high - 0.46], [0.19, top - high - 0.46]], 0.035, BLACK, 0.01);
    const more = on.G ? 0.24 : magazine;
    gun.paint(on.G?.chosen ? CHOSEN : 0, () => gun.plate([[foot[0] - 0.13, foot[1]], [0.02 - grip * lean * 0.9, foot[1]], [0.02 - grip * lean * 0.9 - more * lean, foot[1] - more], [foot[0] - 0.13 - more * lean, foot[1] - more]], 0.135, BLACK, 0.03));
    gun.paint(on.A?.chosen ? CHOSEN : 0, () => { if (on.A) redDot(gun, -0.3, top); else { gun.bar(-0.52, -0.44, top, top + 0.07, 0.1, BLACK, 0.01); gun.bar(front - 0.16, front - 0.08, top, top + 0.07, 0.03, BLACK, 0.008); } });
    gun.paint(on.E?.chosen ? CHOSEN : 0, () => {
      if (on.E && suppressed) gun.tube(front + 0.03, front + 1.0, top - high * 0.45, 0.16, BLACK);
      else if (on.E) { gun.plate([[front, top - high + 0.02], [front + 0.3, top - high + 0.02], [front + 0.36, top - 0.12], [front + 0.3, top - 0.01], [front, top - 0.01]], 0.15, slide, 0.03); for (const at of [0.08, 0.2]) gun.bar(front + at, front + at + 0.05, top - 0.1, top + 0.004, 0.12, BLACK, 0.01); }
    });
    gun.paint(on.I?.chosen ? CHOSEN : 0, () => { if (on.I) { gun.rod([-0.6, top - high - 0.1, 0], [-2.0, top - high - 0.02, 0], 0.045, BLACK); gun.rod([-0.62, foot[1] + 0.5, 0], [-2.0, top - high - 0.72, 0], 0.045, BLACK); gun.bar(-2.1, -1.95, top - high - 0.85, top - high + 0.08, 0.08, BLACK, 0.03); } });
    gun.paint(on.K?.chosen ? CHOSEN : 0, () => { for (const side of [0.155, -0.155]) gun.ball([-0.05, top - high - 0.34, side], [0.05, 0.05, on.K ? 0.045 : 0.02], on.K ? METAL : BLACK); });
    const hang = [foot[0] - 0.05, foot[1] + 0.04];
    gun.paint(on.N?.chosen ? CHOSEN : 0, () => { if (on.N) charm(gun, hang, on.N.code); });
    Object.assign(gun.spots, { A: [-0.25, top + 0.3, 0], E: [front + 0.2, top - high / 2, 0], G: [foot[0] + 0.05, foot[1] - 0.05, 0], K: [-0.05, top - high - 0.34, 0.15], N: [hang[0], hang[1] - 0.5, 0], I: [-1.2, top - high - 0.3, 0], C: [0.24, top - high - 0.35, 0], B: [-0.5, 0.6, 0.1], H: [front, top, 0] });
  }

  // Function = Revolver
  function revolver(gun, on) {
    const line = 2.0;
    gun.plate([[-0.55, line - 0.75], [0.95, line - 0.75], [1.0, line - 0.4], [1.0, line + 0.28], [-0.25, line + 0.3], [-0.55, line + 0.05]], 0.17, STEEL, 0.05);
    gun.tube(-0.05, 0.85, line - 0.12, 0.36, METAL);
    for (let chamber = 0; chamber < 5; chamber += 1) { const turn = (chamber / 5) * 2 * PI + 0.3; gun.rod([0.3, line - 0.12 + 0.37 * sin(turn), 0.37 * cos(turn)], [0.86, line - 0.12 + 0.37 * sin(turn), 0.37 * cos(turn)], 0.06, BLACK); }
    gun.tube(0.95, 3.1, line - 0.38, 0.16, STEEL); gun.tube(3.08, 3.13, line - 0.38, 0.09, BLACK);
    gun.bar(0.95, 3.0, line - 0.12, line + 0.22, 0.14, STEEL, 0.04); gun.bar(-0.1, 3.0, line + 0.24, line + 0.32, 0.1, BLACK, 0.02);
    for (let cut = 0; cut < 9; cut += 1) gun.bar(1.05 + cut * 0.21, 1.15 + cut * 0.21, line + 0.3, line + 0.36, 0.1, BLACK, 0.01);
    gun.paint(on.H?.chosen ? CHOSEN : 0, () => { if (on.H) { gun.bar(1.02, 2.85, line - 0.64, line + 0.16, 0.24, BLACK, 0.07); for (let hole = 0; hole < 5; hole += 1) for (const side of [0.243, -0.243]) gun.plate([[1.2 + hole * 0.32, line - 0.3], [1.38 + hole * 0.32, line - 0.3], [1.42 + hole * 0.32, line - 0.05], [1.24 + hole * 0.32, line - 0.05]], 0.006, METAL, 0.001, side); } });
    gun.paint(on.E?.chosen ? CHOSEN : 0, () => { if (on.E) { gun.bar(3.05, 3.62, line - 0.6, line + 0.16, 0.19, METAL, 0.05); for (const at of [3.17, 3.32, 3.47]) gun.bar(at, at + 0.07, line - 0.3, line + 0.17, 0.2, BLACK, 0.01); } });
    gun.paint(on.B?.chosen ? CHOSEN : 0, () => gun.plate([[-0.55, line - 0.1], [-0.15, line - 0.72], [-0.5, line - 1.75], [-1.02, line - 1.68], [-0.92, line - 1.0], [-0.78, line - 0.45]], on.B ? 0.2 : 0.16, on.B ? GRIP : WOOD, 0.06));
    gun.bar(-0.1, 0.55, line - 1.2, line - 1.13, 0.06, STEEL, 0.02); gun.plate([[0.5, line - 0.74], [0.58, line - 0.74], [0.58, line - 1.15], [0.48, line - 1.2]], 0.06, STEEL, 0.015);
    gun.plate([[0.15, line - 0.75], [0.24, line - 0.75], [0.2, line - 1.06], [0.13, line - 1.06]], 0.035, METAL, 0.01);
    gun.plate([[-0.6, line + 0.08], [-0.42, line + 0.1], [-0.55, line + 0.4], [-0.72, line + 0.38]], 0.06, METAL, 0.02);
    gun.paint(on.N?.chosen ? CHOSEN : 0, () => { if (on.N) charm(gun, [-0.85, line - 1.66], on.N.code); });
    gun.paint(on.A?.chosen ? CHOSEN : 0, () => { if (on.A) redDot(gun, 0.5, line + 0.34); });
    Object.assign(gun.spots, { A: [0.5, line + 0.4, 0], E: [3.35, line - 0.2, 0], B: [-0.6, line - 1.1, 0.15], H: [2.0, line - 0.4, 0.2], N: [-0.85, line - 2.2, 0], G: [0.4, line - 0.1, 0.36], C: [0.2, line - 0.9, 0], K: [0.4, line, 0], I: [-0.9, line - 1, 0] });
  }

  // Function = Shotgun
  function shotgun(gun, on, { barrel = 5.0, tube = 3.4, wood = false, stock = true, rail = false } = {}) {
    const line = 1.7;
    const furniture = wood ? WOOD : GRIP;
    gun.plate([[-0.9, line - 0.42], [1.3, line - 0.42], [1.35, line - 0.1], [1.35, line + 0.2], [-0.7, line + 0.2], [-0.95, line + 0.02]], 0.17, STEEL, 0.05);
    gun.bar(0.1, 0.75, line - 0.02, line + 0.13, 0.176, BLACK, 0.02);
    const end = on.E ? barrel + 0.35 : barrel;
    gun.paint(on.E?.chosen ? CHOSEN : 0, () => { gun.tube(1.3, end, line + 0.07, 0.115, on.E ? METAL : STEEL); gun.tube(end - 0.01, end + 0.02, line + 0.07, 0.085, BLACK); });
    const reach = on.G ? barrel - 0.15 : tube;
    gun.paint(on.G?.chosen ? CHOSEN : 0, () => { gun.tube(1.3, reach, line - 0.2, 0.105, on.G ? METAL : STEEL); gun.tube(reach, reach + 0.1, line - 0.2, 0.12, BLACK); });
    gun.bar(reach - 0.35, reach - 0.22, line - 0.3, line + 0.18, 0.14, BLACK, 0.03);
    gun.plate([[1.75, line - 0.42], [3.0, line - 0.42], [3.1, line - 0.32], [3.1, line - 0.06], [1.7, line - 0.06], [1.7, line - 0.34]], 0.19, furniture, 0.06);
    for (let cut = 0; cut < 8; cut += 1) gun.bar(1.85 + cut * 0.14, 1.9 + cut * 0.14, line - 0.4, line - 0.1, 0.197, BLACK, 0.01);
    if (rail) for (let cut = 0; cut < 11; cut += 1) gun.bar(-0.55 + cut * 0.16, -0.46 + cut * 0.16, line + 0.18, line + 0.27, 0.1, BLACK, 0.01);
    gun.bar(barrel - 0.3, barrel - 0.22, line + 0.17, line + 0.3, 0.025, BLACK, 0.008);
    gun.plate([[-0.9, line - 0.38], [-0.38, line - 0.42], [-0.72, line - 1.25], [-1.12, line - 1.16]], 0.14, furniture, 0.05);
    gun.bar(-0.45, 0.3, line - 0.8, line - 0.74, 0.06, STEEL, 0.02); gun.plate([[0.25, line - 0.42], [0.33, line - 0.42], [0.31, line - 0.76], [0.22, line - 0.8]], 0.06, STEEL, 0.015);
    gun.plate([[-0.12, line - 0.42], [-0.04, line - 0.42], [-0.06, line - 0.66], [-0.13, line - 0.66]], 0.035, METAL, 0.01);
    gun.paint(on.I?.chosen ? CHOSEN : 0, () => { if (stock || on.I) { gun.plate([[-0.9, line - 0.36], [-0.9, line + 0.12], [-1.7, line - 0.02], [-3.1, line - 0.1], [-3.16, line - 0.95], [-2.95, line - 0.97], [-1.6, line - 0.52]], 0.15, on.I ? METAL : furniture, 0.05); gun.bar(-3.27, -3.13, line - 0.97, line - 0.08, 0.15, BLACK, 0.04); } });
    gun.paint(on.C?.chosen ? CHOSEN : 0, () => gun.rod([0.35, line + 0.05, 0.17], [0.35, line + 0.05, on.C ? 0.42 : 0.3], on.C ? 0.065 : 0.045, METAL));
    gun.paint(on.A?.chosen ? CHOSEN : 0, () => { if (on.A) redDot(gun, 0.1, line + 0.26); });
    gun.paint(on.N?.chosen ? CHOSEN : 0, () => { if (on.N) charm(gun, [-1.0, line - 1.15], on.N.code); });
    Object.assign(gun.spots, { A: [0.1, line + 0.35, 0], E: [end - 0.2, line + 0.07, 0], G: [reach - 0.3, line - 0.25, 0], I: [-2.3, line - 0.4, 0.1], C: [0.35, line + 0.05, 0.3], N: [-1.0, line - 1.7, 0], K: [0.5, line - 0.4, 0], B: [-0.8, line - 0.8, 0.12], H: [3, line, 0] });
  }

  // Function = Smg
  function smg(gun, on, { barrel = 2.5, wood = false, curved = 0.35, magazine = 1.15, guard = 1.2 } = {}) {
    const line = 1.85;
    gun.plate([[-1.3, line - 0.28], [1.0, line - 0.3], [1.1, line - 0.05], [1.1, line + 0.28], [-1.15, line + 0.3], [-1.3, line + 0.15]], 0.165, STEEL, 0.05);
    gun.plate([[1.05, line - 0.27], [1.05 + guard, line - 0.2], [1.05 + guard, line + 0.2], [1.05, line + 0.26]], 0.18, wood ? WOOD : GRIP, 0.06);
    for (let cut = 0; cut < 5; cut += 1) for (const side of [0.18, -0.18]) gun.plate([[1.25 + cut * 0.19, line - 0.08], [1.33 + cut * 0.19, line - 0.08], [1.36 + cut * 0.19, line + 0.1], [1.28 + cut * 0.19, line + 0.1]], 0.008, BLACK, 0.002, side);
    for (let cut = 0; cut < 13; cut += 1) gun.bar(-1.05 + cut * 0.17, -0.95 + cut * 0.17, line + 0.28, line + 0.36, 0.1, BLACK, 0.01);
    gun.tube(1.0 + guard, barrel, line + 0.02, 0.075, STEEL);
    gun.paint(on.E?.chosen ? CHOSEN : 0, () => { gun.tube(barrel - 0.02, barrel + (on.E ? 0.55 : 0.22), line + 0.02, on.E ? 0.13 : 0.1, on.E ? METAL : BLACK); if (on.E) for (const at of [0.12, 0.27, 0.42]) gun.bar(barrel + at, barrel + at + 0.06, line - 0.03, line + 0.16, 0.14, BLACK, 0.01); });
    const long = on.G ? magazine * 1.35 : magazine;
    gun.paint(on.G?.chosen ? CHOSEN : 0, () => { const rows = 7; for (let row = 0; row < rows; row += 1) { const at = (part: number): number[] => [0.42 + curved * (part / rows) ** 2 * (long / magazine), line - 0.28 - (part / rows) * long]; const [a, b] = [at(row), at(row + 1)]; gun.plate([[a[0], a[1]], [a[0] + 0.5, a[1]], [b[0] + 0.5, b[1]], [b[0], b[1]]], 0.105, on.G ? METAL : BLACK, 0.02); } });
    gun.paint(on.K?.chosen ? CHOSEN : 0, () => gun.plate([[0.3, line - 0.32], [0.42, line - 0.32], [0.42, line - 0.62], [0.28, line - 0.58]], on.K ? 0.12 : 0.05, on.K ? METAL : BLACK, 0.015));
    gun.plate([[-0.75, line - 0.27], [-0.2, line - 0.29], [-0.5, line - 1.2], [-0.95, line - 1.12]], 0.14, GRIP, 0.05);
    gun.bar(-0.3, 0.3, line - 0.7, line - 0.64, 0.05, STEEL, 0.02);
    gun.plate([[0.0, line - 0.29], [0.08, line - 0.29], [0.06, line - 0.55], [-0.01, line - 0.55]], 0.035, METAL, 0.01);
    gun.paint(on.I?.chosen ? CHOSEN : 0, () => {
      const made = on.I ? METAL : BLACK;
      gun.rod([-1.28, line + 0.13, 0], [-3.0, line + 0.13, 0], 0.05, made); gun.rod([-1.28, line - 0.15, 0], [-3.0, line - 0.5, 0], 0.05, made); gun.bar(-3.12, -2.95, line - 0.72, line + 0.24, 0.1, BLACK, 0.04);
      if (on.I) gun.bar(-2.7, -1.7, line + 0.1, line + 0.27, 0.1, GRIP, 0.04);
    });
    gun.paint(on.C?.chosen ? CHOSEN : 0, () => gun.rod([0.6, line + 0.12, 0.16], [0.6, line + 0.12, on.C ? 0.4 : 0.3], on.C ? 0.06 : 0.04, METAL));
    gun.paint(on.A?.chosen ? CHOSEN : 0, () => { if (on.A) redDot(gun, -0.3, line + 0.35); else { gun.bar(-0.95, -0.85, line + 0.34, line + 0.52, 0.08, BLACK, 0.01); gun.bar(0.85, 0.93, line + 0.34, line + 0.52, 0.03, BLACK, 0.01); } });
    gun.paint(on.N?.chosen ? CHOSEN : 0, () => { if (on.N) charm(gun, [-0.85, line - 1.12], on.N.code); });
    Object.assign(gun.spots, { A: [-0.3, line + 0.5, 0], E: [barrel + 0.25, line, 0], G: [0.8 + curved * 0.6, line - 0.28 - long * 0.8, 0], K: [0.35, line - 0.5, 0.1], I: [-2.3, line - 0.1, 0], C: [0.6, line + 0.12, 0.3], N: [-0.85, line - 1.7, 0], B: [-0.7, line - 0.8, 0.12], H: [1.6, line, 0.15] });
  }

  // Function = Rifle
  function rifle(gun, on, { bolt = true, wood = true, barrel = 5.8, magazine = 0 } = {}) {
    const line = 1.75;
    const furniture = wood ? WOOD : GRIP;
    gun.plate([[-3.4, line - 1.0], [-3.2, line - 1.03], [-1.5, line - 0.5], [-1.05, line - 0.72], [-0.75, line - 0.62], [-0.55, line - 0.36], [3.0, line - 0.3], [3.15, line - 0.2], [3.1, line - 0.06], [-0.9, line - 0.05], [-1.5, line - 0.12], [-3.4, line - 0.18]].slice(0, 3).concat([[-1.5, line - 0.12], [-3.4, line - 0.18]]), 0.15, on.I ? WOOD : furniture, 0.05);
    gun.plate([[-1.55, line - 0.5], [-1.12, line - 0.74], [-0.7, line - 0.6], [-0.55, line - 0.38], [-0.55, line - 0.04], [-1.55, line - 0.12]], 0.14, furniture, 0.05);
    gun.plate([[-0.6, line - 0.38], [2.95, line - 0.32], [3.1, line - 0.2], [3.05, line - 0.05], [-0.6, line - 0.04]], 0.165, furniture, 0.05);
    gun.paint(on.I?.chosen ? CHOSEN : 0, () => { gun.bar(-3.53, -3.38, line - 1.02, line - 0.16, on.I ? 0.17 : 0.15, BLACK, 0.04); if (on.I) gun.plate([[-2.9, line - 0.18], [-1.9, line - 0.14], [-2.0, line + 0.06], [-2.8, line + 0.04]], 0.14, WOOD, 0.05); });
    gun.tube(-0.75, 1.3, line + 0.08, 0.15, STEEL); gun.bar(-0.6, 1.2, line - 0.08, line + 0.05, 0.14, STEEL, 0.03); gun.bar(0.1, 0.8, line + 0.06, line + 0.18, 0.152, BLACK, 0.02);
    gun.paint(on.E?.chosen ? CHOSEN : 0, () => { gun.tube(1.25, 2.0, line + 0.08, 0.14, on.E ? METAL : STEEL, 0.1); gun.tube(2.0, barrel, line + 0.08, 0.1, on.E ? METAL : STEEL, 0.075); gun.tube(barrel - 0.01, barrel + 0.02, line + 0.08, 0.045, BLACK); });
    if (!bolt) { gun.tube(barrel, barrel + 0.35, line + 0.08, 0.1, BLACK); gun.tube(2.0, 4.0, line - 0.1, 0.06, STEEL); }
    gun.paint(on.C?.chosen ? CHOSEN : 0, () => { if (bolt) { gun.tube(-1.1, -0.72, line + 0.08, 0.1, METAL); gun.rod([-0.55, line + 0.06, 0.12], [-0.68, line - 0.2, 0.42], 0.04, METAL); gun.ball([-0.69, line - 0.23, 0.45], [0.09, 0.09, 0.09], on.C ? METAL : BLACK); } else gun.rod([0.5, line + 0.12, 0.14], [0.5, line + 0.12, on.C ? 0.42 : 0.3], on.C ? 0.06 : 0.045, METAL); });
    gun.bar(-0.45, 0.25, line - 0.72, line - 0.66, 0.05, STEEL, 0.02); gun.plate([[0.2, line - 0.36], [0.28, line - 0.36], [0.26, line - 0.68], [0.18, line - 0.72]], 0.05, STEEL, 0.015); gun.plate([[-0.18, line - 0.36], [-0.1, line - 0.36], [-0.12, line - 0.6], [-0.19, line - 0.6]], 0.03, METAL, 0.01);
    const long = magazine && (on.G ? magazine * 1.5 : magazine);
    gun.paint(on.G?.chosen ? CHOSEN : 0, () => { if (long) gun.plate([[0.42, line - 0.34], [1.12, line - 0.34], [1.18, line - 0.34 - long], [0.48, line - 0.38 - long]], 0.11, on.G ? METAL : BLACK, 0.03); });
    gun.paint(on.A?.chosen ? CHOSEN : 0, () => { if (on.A) scope(gun, 0.2, line + 0.18, bolt ? 2.9 : 2.3, /401/.test(on.A.code)); else { gun.bar(1.5, 1.6, line + 0.2, line + 0.33, 0.06, BLACK, 0.01); gun.bar(barrel - 0.3, barrel - 0.22, line + 0.14, line + 0.34, 0.025, BLACK, 0.008); } });
    gun.paint(on.N?.chosen ? CHOSEN : 0, () => { if (on.N) charm(gun, [-1.5, line - 0.5], on.N.code); });
    Object.assign(gun.spots, { A: [0.2, line + 0.55, 0], E: [barrel - 0.8, line + 0.08, 0], G: [0.8, line - 0.4 - long * 0.7, 0], I: [-2.6, line - 0.4, 0.1], C: bolt ? [-0.69, line - 0.23, 0.45] : [0.5, line + 0.12, 0.35], N: [-1.5, line - 1.05, 0], K: [0.5, line - 0.5, 0], B: [-1.1, line - 0.5, 0.1], H: [2, line, 0.1] });
  }

  // Function = Hatchet
  function hatchet(gun, on) {
    gun.paint(on.B?.chosen ? CHOSEN : 0, () => { gun.plate([[-2.2, 1.35], [0.9, 1.42], [0.9, 1.66], [-2.0, 1.62], [-2.3, 1.72]], 0.1, on.B ? GRIP : WOOD, 0.05); if (on.B) for (let wrap = 0; wrap < 8; wrap += 1) gun.bar(-1.95 + wrap * 0.16, -1.87 + wrap * 0.16, 1.33, 1.66, 0.115, BLACK, 0.02); });
    gun.plate([[0.75, 1.3], [1.35, 1.3], [1.4, 1.75], [0.75, 1.78]], 0.16, STEEL, 0.05);
    gun.paint(on.C?.chosen ? CHOSEN : 0, () => { gun.plate([[0.8, 1.35], [1.32, 1.32], [1.62, 0.55], [1.2, 0.3], [0.5, 0.5]], 0.05, METAL, 0.045); gun.plate([[0.9, 1.75], [1.3, 1.75], [1.18, 2.25], [1.05, 2.25]], 0.09, STEEL, 0.04); });
    Object.assign(gun.spots, { B: [-1.3, 1.5, 0.1], C: [1.1, 0.55, 0], N: [-2.2, 1.4, 0], A: [1, 2, 0], E: [1.4, 1, 0], G: [0, 1.5, 0], I: [-2, 1.5, 0], K: [0, 1.5, 0], H: [0.5, 1.5, 0] });
  }

  // Function = Knife
  function knife(gun, _on, { long = 2.0, curved = 0.12, grip = GRIP, wide = 0.3 } = {}) {
    gun.plate([[-1.35, 1.1], [-0.05, 1.12], [-0.05, 1.4], [-1.3, 1.42], [-1.42, 1.25]], 0.11, grip, 0.05);
    gun.bar(-0.08, 0.06, 1.0, 1.5, 0.12, STEEL, 0.03);
    gun.plate([[0.04, 1.14], [long * 0.72, 1.12 + curved * 0.5], [long, 1.14 + wide + curved], [long * 0.55, 1.14 + wide], [0.04, 1.14 + wide * 0.92]], 0.035, METAL, 0.032);
  }

  // Function = Launcher
  function launcher(gun) {
    gun.tube(-3.4, 2.6, 1.9, 0.17, STEEL); gun.tube(-3.9, -3.3, 1.9, 0.34, STEEL, 0.17); gun.tube(-1.2, 0.9, 1.9, 0.24, WOOD);
    gun.tube(2.55, 3.3, 1.9, 0.1, GRIP, 0.36); gun.tube(3.3, 4.5, 1.9, 0.36, GRIP, 0.07);
    for (const at of [-0.1, 1.15]) gun.plate([[at, 1.75], [at + 0.3, 1.75], [at + 0.12, 0.95], [at - 0.18, 1.0]], 0.11, WOOD, 0.04);
    gun.bar(0.3, 0.45, 2.1, 2.6, 0.05, BLACK, 0.02);
  }

  const MODELS: Record<string, [any, any?]> = {
    it10_00_000: [pistol, { slide: STEEL, frame: BLACK, long: 2.1 }], it10_00_001: [pistol, { slide: METAL, frame: METAL, long: 1.9, rail: false }], it10_00_002: [pistol, { slide: STEEL, frame: BLACK, suppressed: true }],
    it10_00_003: [pistol, { slide: STEEL, frame: STEEL, long: 1.6, grip: 0.9, rail: false, high: 0.3 }], it10_00_004: [pistol, { slide: BLACK, frame: METAL, long: 2.3 }], it10_00_005: [pistol, { slide: BLACK, frame: BLACK, suppressed: true }], it10_00_006: [pistol, { slide: METAL, frame: BLACK, long: 2.35, high: 0.38, grip: 1.25 }],
    it10_01_000: [shotgun, { rail: true, barrel: 4.6, tube: 3.5 }], it10_01_002: [shotgun, { wood: true }], it10_01_003: [shotgun, { rail: true, barrel: 4.9, tube: 3.9 }], it10_02_000: [revolver],
    it10_03_000: [smg, { wood: true, curved: 0.5, magazine: 1.3, barrel: 2.9 }], it10_03_001: [smg, { curved: 0.16, barrel: 2.5 }], it10_03_003: [smg, { curved: 0, magazine: 0.9, barrel: 2.35, guard: 0.9 }], it10_04_000: [launcher],
    it10_05_000: [rifle, { bolt: true }], it10_05_001: [rifle, { bolt: false, magazine: 0.6, barrel: 5.2 }], it10_05_002: [rifle, { bolt: true, wood: false, barrel: 4.6 }],
    it10_20_001: [hatchet], it10_20_003: [knife, { long: 1.3, grip: WOOD }], it10_20_005: [knife, { long: 2.0 }], it10_20_006: [knife, { long: 2.5, wide: 0.36 }], it10_20_007: [knife, { long: 2.3, wide: 0.42 }], it10_20_008: [knife, { long: 3.2, wide: 0.24, curved: 0.3 }], it10_20_009: [knife, { long: 2.6, wide: 0.34, grip: BLACK }],
  };
  const made = new Map<string, any>();

  // Function = Shape Of
  // The weapon with its parts: `on` is { [place]: { code, chosen } }.
  function shapeOf(code, on: Record<string, any> = {}) {
    const fitted = Object.entries(on).filter(([, part]) => part);
    const key = `${code}|${fitted.map(([place, part]) => `${place}${part.code}${part.chosen ? '!' : ''}`).sort().join()}`;
    if (!made.has(key)) {
      const [draw, options] = MODELS[code] || MODELS.it10_00_006;
      const gun = builder();
      draw(gun, Object.fromEntries(fitted), options);
      const shape: any = gun.mesh.finish();
      const low = [Infinity, Infinity, Infinity];
      const high = [-Infinity, -Infinity, -Infinity];
      for (let point = 0; point < shape.points.length; point += 1) { low[point % 3] = min(low[point % 3], shape.points[point]); high[point % 3] = max(high[point % 3], shape.points[point]); }
      const shift = [-(low[0] + high[0]) / 2, 0.25 - low[1], 0];
      for (let point = 0; point < shape.points.length; point += 1) shape.points[point] += shift[point % 3];
      shape.size = [high[0] - low[0], high[1] - low[1] + 0.5, max(0.8, high[2] - low[2])];
      shape.spots = Object.fromEntries(Object.entries(gun.spots).map(([place, point]) => [place, point.map((value, part) => value + shift[part])]));
      if (made.size > 80) made.clear();
      made.set(key, shape);
    }
    return made.get(key);
  }

  return { shapeOf, known: code => Boolean(MODELS[code]) };
});
