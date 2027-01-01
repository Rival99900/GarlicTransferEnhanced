// GarlicTransfer Enhanced 0.6.2: the vehicles of the Garage page, in 3D.
//
// Our own shapes, drawn with WebGL and nothing else: one body for each kind of
// vehicle (a coupe, a pickup, a bike, a helicopter...), with the paint, the
// plate and the spoiler the player chose. They are not the models of the game.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorCars = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  // What a surface is made of (`kind` in the shader).
  const [PAINT, GLASS, RUBBER, METAL, HEADLIGHT, TAILLIGHT, BLACK, PLATE, BLUE] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
  // 9 to 14 are for the weapons (save_editor_guns.js): gunmetal, wood, grip, the chosen part, bright steel, black steel.
  const { min, max, abs, sqrt, sin, cos, PI, hypot } = Math;
  const clamp = (value, low = 0, high = 1) => max(low, min(high, value));
  const smooth = (from, to, value) => { const part = clamp((value - from) / (to - from)); return part * part * (3 - 2 * part); };
  const mix = (from, to, part) => from + (to - from) * part;

  // Metres: length, width, height, bottom, wheel, the axles, the hood, the belt
  // line, the trunk, then the greenhouse: windshield base, roof, rear window.
  const base = { l: 4.5, w: 1.84, h: 1.38, b: 0.2, r: 0.34, front: 1.38, back: -1.32, nose: 0.62, hood: 0.86, belt: 0.93, trunk: 0.95, tail: 0.9, cowl: 0.92, roofFront: 0.12, roofBack: -0.85, rear: -1.62, round: 0.42 };
  const BODIES: Record<string, any> = {
    coupe: base,
    sports: { ...base, l: 4.45, w: 1.92, h: 1.27, b: 0.15, r: 0.35, nose: 0.52, hood: 0.78, belt: 0.86, trunk: 0.9, tail: 0.88, cowl: 0.88, roofFront: 0.05, roofBack: -0.6, rear: -1.7 },
    super: { ...base, l: 4.55, w: 2.02, h: 1.14, b: 0.12, r: 0.36, nose: 0.42, hood: 0.66, belt: 0.79, trunk: 0.86, tail: 0.84, cowl: 1.12, roofFront: 0.32, roofBack: -0.3, rear: -1.75, round: 0.6 },
    muscle: { ...base, l: 4.85, w: 1.94, h: 1.36, b: 0.19, r: 0.36, front: 1.52, back: -1.36, nose: 0.74, hood: 0.92, belt: 0.95, trunk: 0.99, tail: 0.96, cowl: 0.68, roofFront: 0.0, roofBack: -0.85, rear: -1.72, round: 0.26 },
    sedan: { ...base, l: 4.85, w: 1.86, h: 1.45, front: 1.45, back: -1.4, nose: 0.66, hood: 0.9, belt: 0.96, trunk: 1.02, tail: 0.98, cowl: 1.0, roofFront: 0.3, roofBack: -0.95, rear: -1.72, round: 0.36 },
    suv: { ...base, l: 4.75, w: 1.97, h: 1.78, b: 0.27, r: 0.41, front: 1.42, back: -1.4, nose: 0.86, hood: 1.1, belt: 1.17, trunk: 1.17, tail: 1.15, cowl: 1.02, roofFront: 0.42, roofBack: -1.95, rear: -2.3, round: 0.3 },
    pickup: { ...base, l: 5.45, w: 2.0, h: 1.86, b: 0.34, r: 0.43, front: 1.75, back: -1.68, nose: 0.98, hood: 1.17, belt: 1.24, trunk: 1.2, tail: 1.2, cowl: 1.18, roofFront: 0.65, roofBack: -0.55, rear: -0.72, round: 0.22, bed: true },
    offroad: { ...base, l: 4.2, w: 1.95, h: 1.88, b: 0.42, r: 0.48, front: 1.35, back: -1.28, nose: 1.02, hood: 1.16, belt: 1.22, trunk: 1.22, tail: 1.22, cowl: 0.75, roofFront: 0.5, roofBack: -1.75, rear: -1.88, round: 0.16, spare: true },
    van: { ...base, l: 5.1, w: 2.0, h: 2.05, b: 0.24, r: 0.36, front: 1.6, back: -1.5, nose: 0.86, hood: 1.1, belt: 1.2, trunk: 1.2, tail: 1.2, cowl: 1.75, roofFront: 0.85, roofBack: -2.4, rear: -2.5, round: 0.24, panel: true },
    truck: { ...base, l: 6.6, w: 2.3, h: 2.6, b: 0.45, r: 0.5, front: 2.25, back: -2.0, nose: 1.3, hood: 1.5, belt: 1.55, trunk: 0.95, tail: 0.95, cowl: 2.35, roofFront: 1.95, roofBack: 0.95, rear: 0.85, round: 0.2, box: true },
    military: { ...base, l: 5.6, w: 2.45, h: 2.15, b: 0.55, r: 0.55, front: 1.75, back: -1.7, nose: 1.2, hood: 1.45, belt: 1.5, trunk: 1.5, tail: 1.45, cowl: 1.35, roofFront: 0.8, roofBack: -1.9, rear: -2.3, round: 0.1, turret: true },
  };
  const CLASSES = {
    Coupes: 'coupe', Sports: 'sports', Supercars: 'super', 'Muscle Cars': 'muscle', Sedans: 'sedan', SUVs: 'suv', Pickups: 'pickup', Vans: 'van', Bikes: 'bike', Aircraft: 'plane', Watercraft: 'boat',
    'Off-Road Vehicles': 'offroad', Trucks: 'truck', Utility: 'truck', Industrial: 'truck', Military: 'military', Emergency: 'van', 'Transport Vehicles': 'van', 'Other land vehicles': 'sedan', Unclassified: 'sedan', Trailers: 'truck', Trains: 'truck',
  };
  const NAMED: [RegExp, string][] = [
    [/buzzard|maverick|cargobob|valkyrie|sparrow|heli|hunter|frogger|swift|skylift|annihilator|savage|akula/i, 'helicopter'],
    [/tank|rhino/i, 'tank'], [/lazer|hydra|raiju|jet/i, 'plane'], [/ambulance|stockade|pumper|brute|mule|boxville/i, 'truck'], [/bmx|bicycle|cruiser bike|quad|blazer|bike/i, 'bike'],
  ];

  // The classes of GTA V say enough on their own: a Jetmax is a boat, not a plane.
  const SURE = { Boats: 'boat', Helicopters: 'helicopter', Planes: 'plane', Motorcycles: 'bike', Super: 'super', 'Open Wheel': 'super', Muscle: 'muscle', 'Sports Classics': 'coupe', Compacts: 'coupe', 'Off-Road': 'offroad', Commercial: 'truck', Service: 'van' };

  // Function = Body Of
  function bodyOf(car) {
    if (SURE[car?.class]) return SURE[car.class];
    const named = NAMED.find(([words]) => words.test(car?.name || ''));
    return named ? named[1] : CLASSES[car?.class] || 'sedan';
  }

  // ── Shapes ──
  function mesh() {
    const [points, normals, kinds, faces]: number[][] = [[], [], [], []];
    const vertex = (point, kind) => { points.push(...point); normals.push(0, 0, 0); kinds.push(kind); return kinds.length - 1; };
    const triangle = (a, b, c) => faces.push(a, b, c);
    const quad = (a, b, c, d, kind) => { const [i, j, k, l] = [a, b, c, d].map(point => vertex(point, kind)); triangle(i, j, k); triangle(i, k, l); };

    // Rows of points joined into a smooth skin; kindAt(row, column) paints it.
    function skin(rows, kindAt, flip = false) {
      const at = new Map();
      const node = (row, column, kind) => {
        const key = `${row},${column},${kind}`;
        if (!at.has(key)) at.set(key, vertex(rows[row][column], kind));
        return at.get(key);
      };
      for (let row = 0; row + 1 < rows.length; row += 1) {
        for (let column = 0; column + 1 < rows[row].length; column += 1) {
          const kind = kindAt(row, column);
          if (kind < 0) continue;
          const [a, b, c, d] = [node(row, column, kind), node(row + 1, column, kind), node(row + 1, column + 1, kind), node(row, column + 1, kind)];
          if (flip) { triangle(a, c, b); triangle(a, d, c); } else { triangle(a, b, c); triangle(a, c, d); }
        }
      }
    }

    function box([x, y, z], [w, h, d], kind, slope = 0) {
      const [a, b, c] = [w / 2, h / 2, d / 2];
      const corner = (i, j, k) => [x + i * a - (j > 0 ? slope * i : 0), y + j * b, z + k * c];
      quad(corner(1, -1, -1), corner(1, 1, -1), corner(1, 1, 1), corner(1, -1, 1), kind); quad(corner(-1, -1, 1), corner(-1, 1, 1), corner(-1, 1, -1), corner(-1, -1, -1), kind);
      quad(corner(-1, 1, -1), corner(-1, 1, 1), corner(1, 1, 1), corner(1, 1, -1), kind); quad(corner(-1, -1, 1), corner(-1, -1, -1), corner(1, -1, -1), corner(1, -1, 1), kind);
      quad(corner(-1, -1, 1), corner(1, -1, 1), corner(1, 1, 1), corner(-1, 1, 1), kind); quad(corner(1, -1, -1), corner(-1, -1, -1), corner(-1, 1, -1), corner(1, 1, -1), kind);
    }

    function ellipsoid([x, y, z], [a, b, c], kind, low = -PI / 2) {
      const rows: any[] = [];
      for (let i = 0; i <= 18; i += 1) {
        const up = mix(low, PI / 2, i / 18);
        rows.push(Array.from({ length: 33 }, (_, j) => [x + a * cos(up) * cos((j / 32) * 2 * PI), y + b * sin(up), z + c * cos(up) * sin((j / 32) * 2 * PI)]));
      }
      skin(rows, () => (typeof kind === 'function' ? kind() : kind));
    }

    // A tube between two points.
    function tube(from, to, radius, kind, end = radius, sides = 14) {
      const axis = to.map((value, index) => value - from[index]);
      const long = hypot(...axis as [number, number, number]);
      const [ax, ay, az] = axis.map(value => value / long);
      const side = abs(ay) > 0.9 ? [1, 0, 0] : [-az, 0, ax].map(value => value / hypot(ax, az));
      const other = [ay * side[2] - az * side[1], az * side[0] - ax * side[2], ax * side[1] - ay * side[0]];
      const ring = (center, size) => Array.from({ length: sides + 1 }, (_, index) => {
        const turn = (index / sides) * 2 * PI;
        return center.map((value, part) => value + size * (cos(turn) * side[part] + sin(turn) * other[part]));
      });
      skin([ring(from, 0), ring(from, radius)], () => kind, true); skin([ring(from, radius), ring(to, end)], () => kind, true); skin([ring(to, end), ring(to, 0)], () => kind, true);
    }

    // A wheel seen from its side: tyre, rim, spokes, brake.
    function wheel(x, y, z, r, width, out) {
      const turn = (radius, depth) => Array.from({ length: 41 }, (_, index) => { const angle = (index / 40) * 2 * PI; return [x + radius * cos(angle), y + radius * sin(angle), z + depth * out]; });
      const half = width / 2;
      skin([turn(r * 0.66, half * 0.9), turn(r * 0.93, half), turn(r, half * 0.72), turn(r, -half * 0.72), turn(r * 0.9, -half), turn(0, -half)], () => RUBBER, out < 0);
      skin([turn(r * 0.6, half * 0.5), turn(r * 0.64, half * 0.98), turn(r * 0.69, half * 0.95)], () => METAL, out < 0);
      skin([turn(0, half * 0.1), turn(r * 0.62, half * 0.1)], () => BLACK, out > 0);
      skin([turn(0, half * 0.22), turn(r * 0.45, half * 0.22)], () => RUBBER, out > 0);
      for (let spoke = 0; spoke < 5; spoke += 1) {
        for (const lean of [-0.13, 0.13]) {
          const angle = (spoke / 5) * 2 * PI + PI / 2;
          const at = (radius, shift, depth) => [x + radius * cos(angle + shift), y + radius * sin(angle + shift), z + depth * half * out];
          tube(at(r * 0.12, 0, 0.72), at(r * 0.63, lean, 0.88), r * 0.055, METAL, r * 0.04, 8);
        }
      }
      ellipsoid([x, y, z + half * 0.7 * out], [r * 0.13, r * 0.13, half * 0.22], METAL);
    }

    function finish(shift = 0) {
      for (let point = 0; point < points.length; point += 3) points[point] += shift;
      for (let face = 0; face < faces.length; face += 3) {
        const [a, b, c] = [faces[face] * 3, faces[face + 1] * 3, faces[face + 2] * 3];
        const u = [0, 1, 2].map(part => points[b + part] - points[a + part]);
        const v = [0, 1, 2].map(part => points[c + part] - points[a + part]);
        const cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        for (const corner of [a, b, c]) for (const part of [0, 1, 2]) normals[corner + part] += cross[part];
      }
      return { points: new Float32Array(points), normals: new Float32Array(normals), kinds: new Float32Array(kinds), faces: new Uint32Array(faces) };
    }
    return { quad, skin, box, ellipsoid, tube, wheel, finish };
  }

  // Function = Car
  // The skin of a car: sections from the tail to the nose, then the cabin.
  function car(spec, options) {
    const shape = mesh();
    const { l, w, h, b, r } = spec;
    const half = l / 2;
    const steps = 96;
    const xs = Array.from({ length: steps + 1 }, (_, index) => -half + (l * index) / steps);
    const plan = x => { const end = max(0, abs(x) - (half - spec.round)) / spec.round; return (w / 2) * (0.72 + 0.28 * sqrt(max(0, 1 - end ** 2.4))); };
    const top = x => (x > spec.cowl ? mix(spec.hood, spec.nose, smooth(spec.cowl, half, x) ** 1.5) : x > spec.rear ? mix(spec.belt, spec.hood, smooth(spec.cowl - 0.35, spec.cowl, x)) : mix(spec.tail, spec.trunk, smooth(-half, -half + 0.3, x)));
    const arch = r * 1.17;
    const sides = [1, -1];

    for (const side of sides) {
      const rows = xs.map(x => {
        const roof = top(x);
        const flare = 0.035 * (Math.exp(-(((x - spec.front) / 0.42) ** 2)) + Math.exp(-(((x - spec.back) / 0.42) ** 2)));
        const wide = plan(x) + flare - 0.035;
        const end = smooth(half - 0.28, half, abs(x));
        const low = b + 0.13 * end;
        const near = [spec.front, spec.back].find(axle => abs(x - axle) < arch);
        const cut = near === undefined ? 0 : r + sqrt(arch * arch - (x - near) ** 2);
        // The fenders rise over the wheels of the low cars.
        const fender = max(...[spec.front, spec.back].map(axle => (r + arch + 0.055) * (1 - 0.32 * smooth(arch * 0.75, arch * 2.1, abs(x - axle)))));
        const section: [number, number][] = [[0, low], [0.86, low], [0.965, low + 0.07], [1, mix(low, roof, 0.36)], [0.995, mix(low, roof, 0.56)], [1.012, mix(low, roof, 0.7)], [0.975, mix(low, roof, 0.86)], [0.915, roof - 0.045], [0.84, roof], [0.6, roof + 0.022], [0.3, roof + 0.034], [0, roof + 0.038]];
        return section.map(([part, y], index) => [x, index > 5 && index < 9 ? max(y, fender - [0.035, 0.012, 0][index - 6]) : index > 0 && index < 6 && cut ? max(y, cut + index * 0.004) : y, side * part * wide]);
      });
      // The bed of a pickup is a hole behind the cabin.
      const bed = (row, column) => spec.bed && column >= 8 && xs[row] < spec.rear - 0.06 && xs[row] > -half + 0.1;
      shape.skin(rows, (row, column) => (column < 2 ? BLACK : bed(row, column) ? -1 : PAINT), side < 0);
      for (const [row, flip] of [[0, false], [steps, true]] as [number, boolean][]) {
        const edge = rows[row];
        shape.skin([edge, edge.map(([x, y]) => [x + (flip ? 0.03 : -0.03), y, 0])], (_, column) => (column < 4 ? BLACK : PAINT), (side < 0) !== flip);
      }
      cabin(side);
      lights(side);
      for (const axle of [spec.front, spec.back]) shape.wheel(axle, r, side * (w / 2 - 0.12), r, r * 0.66, side);
      shape.box([spec.cowl - 0.22, spec.belt + 0.09, side * (w / 2 + 0.06)], [0.13, 0.11, 0.2], PAINT, 0.02);
      shape.box([mix(spec.front, spec.back, 0.5), b + 0.05, side * (w / 2 - 0.06)], [spec.front - spec.back - 2.3 * r, 0.07, 0.1], BLACK);
      for (const door of spec.panel || spec.bed ? [0.52] : [0.5, 0.78]) shape.box([mix(spec.cowl, spec.rear, door), spec.belt - 0.13, side * (w / 2 - 0.012)], [0.17, 0.022, 0.03], METAL);
    }

    function cabin(side) {
      const from = spec.rear - 0.02;
      const to = spec.cowl + 0.02;
      const across = Array.from({ length: 61 }, (_, index) => mix(from, to, index / 60));
      const roofAt = x => (x > spec.roofFront ? mix(h, top(x), smooth(spec.roofFront, to, x) ** 1.12) : x < spec.roofBack ? mix(h, top(x), smooth(spec.roofBack, from, x) ** 1.25) : h - 0.02 * ((x - (spec.roofFront + spec.roofBack) / 2) / 0.8) ** 2);
      const rows = across.map(x => {
        const [low, high] = [top(x) - 0.01, max(top(x), roofAt(x))];
        const tall = high - low;
        const wide = plan(x) * 0.93;
        const lean = 0.24 * (tall / max(0.3, h - spec.belt)) * (spec.panel || spec.box ? 0.4 : 1);
        return [[1, 0], [0.995, 0.09], [1 - lean * 0.78, 0.84], [1 - lean * 0.95, 0.945], [1 - lean * 1.18, 0.99], [0.42, 1.012], [0, 1.02]].map(([part, up]) => [x, low + tall * up, side * wide * part]);
      });
      const pillar = x => spec.panel ? x < spec.roofFront - 1.0 : abs(x - mix(spec.roofFront, spec.roofBack, spec.l > 4.6 && !spec.bed ? 0.36 : 0.62)) < 0.035 || x < from + 0.1 || x > to - 0.05;
      shape.skin(rows, (row, column) => {
        const x = across[row];
        if (column === 1) return pillar(x) ? (spec.panel ? PAINT : BLACK) : GLASS;
        if (column >= 3 && (x > spec.roofFront + 0.03 && x < to - 0.03 || x < spec.roofBack - 0.02 && x > from + 0.02)) return column === 3 ? BLACK : GLASS;
        return PAINT;
      }, side < 0);
    }

    function lights(side) {
      const wide = w / 2;
      const slim = spec.h < 1.4;
      const front = max(top(half - 0.1), (r + arch) * 0.86);
      const back = top(-half + 0.08);
      shape.ellipsoid([half - spec.round * (slim ? 0.2 : 0.3), front - (slim ? 0.075 : 0.09), side * wide * 0.7], [slim ? 0.2 : 0.16, slim ? 0.06 : 0.095, wide * 0.21], HEADLIGHT);
      shape.box([-half - 0.006, back - 0.13, side * wide * 0.52], [0.07, slim ? 0.05 : 0.11, wide * 0.38], TAILLIGHT);
      shape.tube([-half - 0.06, b + 0.13, side * wide * 0.42], [-half + 0.2, b + 0.13, side * wide * 0.42], 0.045, METAL);
    }

    shape.box([half + 0.005, mix(b, spec.nose, 0.52), 0], [0.08, 0.13, w * 0.5], BLACK);
    if (spec.bed) {
      const [start, stop] = [spec.rear - 0.06, -half + 0.1];
      const floor = spec.belt - 0.45;
      shape.box([(start + stop) / 2, floor, 0], [start - stop, 0.04, w * 0.76], BLACK);
      for (const side of sides) shape.box([(start + stop) / 2, (floor + spec.trunk) / 2, side * w * 0.385], [start - stop, spec.trunk - floor, 0.05], BLACK);
      shape.box([stop, (floor + spec.trunk) / 2, 0], [0.06, spec.trunk - floor, w * 0.76], PAINT);
    }
    if (spec.box) shape.box([(spec.rear - 0.12 - half) / 2, h * 0.68, 0], [half + spec.rear - 0.12, h * 0.68, w * 0.98], PAINT);
    if (spec.spare) shape.tube([-half - 0.16, 1.0, 0], [-half + 0.02, 1.0, 0], r * 0.86, RUBBER, r * 0.86, 28);
    if (spec.turret) {
      shape.tube([-0.4, h, 0], [-0.4, h + 0.32, 0], 0.62, PAINT, 0.5, 24);
      shape.tube([-0.2, h + 0.2, 0], [1.9, h + 0.32, 0], 0.07, METAL, 0.055);
    }
    if (options.spoiler && !spec.box) {
      const y = (spec.panel || spec.h > 1.7 && !spec.bed ? h : spec.trunk) + 0.24;
      const x = spec.panel || spec.h > 1.7 && !spec.bed ? spec.roofBack - 0.1 : -half + 0.24;
      shape.box([x, y, 0], [0.32, 0.035, w * 0.88], PAINT, -0.02);
      for (const side of sides) { shape.box([x + 0.02, y - 0.13, side * w * 0.27], [0.16, 0.24, 0.03], BLACK, 0.05); shape.box([x, y + 0.03, side * w * 0.44], [0.34, 0.16, 0.025], PAINT); }
    }
    if (options.police) {
      const x = (spec.roofFront + spec.roofBack) / 2;
      shape.box([x, h + 0.07, 0.32], [0.26, 0.11, 0.6], BLUE); shape.box([x, h + 0.07, -0.32], [0.26, 0.11, 0.6], TAILLIGHT); shape.box([x, h + 0.025, 0], [0.3, 0.035, 1.3], BLACK);
    }
    plate(shape, half + 0.05, mix(b, spec.nose, 0.36), 1);
    plate(shape, -half - 0.045, mix(b, spec.tail, 0.5), -1);
    return { ...shape.finish(), size: [l, h, w] };
  }

  // The plates are drawn with the text the player typed: their place says which corner is which.
  function plate(shape, x, y, way) {
    const [a, c] = [0.26, 0.07];
    shape.quad([x, y - c, way * a], [x, y - c, -way * a], [x, y + c, -way * a], [x, y + c, way * a], PLATE);
  }

  function bike(options) {
    const shape = mesh();
    const r = 0.33;
    for (const x of [0.72, -0.72]) {
      shape.wheel(x, r, 0.04, r, 0.09, 1); shape.wheel(x, r, -0.04, r, 0.09, -1);
    }
    for (const side of [1, -1]) {
      shape.tube([0.72, r, side * 0.11], [0.42, 0.95, side * 0.1], 0.028, METAL); shape.tube([-0.72, r, side * 0.1], [-0.12, 0.42, side * 0.1], 0.03, BLACK);
      shape.tube([0.42, 1.02, side * 0.06], [0.26, 1.06, side * 0.36], 0.018, BLACK); shape.tube([-0.05, 0.3, side * 0.16], [-0.95, 0.42, side * 0.17], 0.05, METAL, 0.065);
    }
    shape.ellipsoid([0.16, 0.84, 0], [0.33, 0.17, 0.17], PAINT); shape.ellipsoid([0.05, 0.47, 0], [0.32, 0.22, 0.17], METAL);
    shape.ellipsoid([-0.38, 0.82, 0], [0.42, 0.07, 0.15], BLACK); shape.ellipsoid([-0.62, 0.86, 0], [0.32, 0.09, 0.11], PAINT);
    shape.ellipsoid([0.5, 0.9, 0], [0.2, 0.19, 0.16], PAINT); shape.ellipsoid([0.64, 0.88, 0], [0.09, 0.09, 0.09], HEADLIGHT); shape.ellipsoid([-0.92, 0.86, 0], [0.05, 0.04, 0.09], TAILLIGHT);
    shape.ellipsoid([0.72, r * 2 + 0.03, 0], [0.24, 0.035, 0.085], PAINT);
    plate(shape, -1.02, 0.62, -1);
    void options;
    return { ...shape.finish(), size: [2.1, 1.15, 0.8] };
  }

  function helicopter() {
    const shape = mesh();
    shape.ellipsoid([0.9, 1.35, 0], [1.6, 0.85, 0.85], PAINT); shape.ellipsoid([1.42, 1.5, 0], [1.18, 0.7, 0.78], GLASS);
    shape.tube([-0.3, 1.55, 0], [-4.0, 1.85, 0], 0.42, PAINT, 0.13, 20); shape.box([-4.0, 2.2, 0], [0.5, 1.0, 0.07], PAINT, 0.18); shape.box([-3.6, 1.86, 0], [0.4, 0.05, 1.5], PAINT);
    shape.tube([0.5, 2.1, 0], [0.5, 2.62, 0], 0.09, METAL);
    for (const turn of [0.4, 0.4 + PI / 2]) shape.tube([0.5 - 3.4 * cos(turn), 2.62, -3.4 * sin(turn)], [0.5 + 3.4 * cos(turn), 2.62, 3.4 * sin(turn)], 0.055, BLACK);
    for (const side of [1, -1]) {
      shape.tube([-1.0, 0.12, side * 0.85], [2.0, 0.12, side * 0.85], 0.05, METAL);
      for (const x of [0.1, 1.2]) shape.tube([x, 0.12, side * 0.85], [x, 0.85, side * 0.5], 0.04, METAL);
      shape.tube([-4.1, 2.3, side * 0.1], [-4.1, 2.3, side * 0.14], 0.42, BLACK, 0.42, 24);
    }
    return { ...shape.finish(1.05), size: [6.9, 2.7, 3.2] };
  }

  function tank() {
    const shape = mesh();
    shape.skin([1.3, -1.3].map(z => [[-3.1, 0.75, z], [-3.2, 1.25, z], [-2.9, 1.5, z], [1.6, 1.5, z], [3.3, 0.95, z], [2.6, 0.5, z], [-2.8, 0.5, z]]), () => PAINT);
    for (const side of [1, -1]) {
      shape.skin([[-3.1, 0.75], [-3.2, 1.25], [-2.9, 1.5], [1.6, 1.5], [3.3, 0.95], [2.6, 0.5]].map(([x, y]) => [[x, y, side * 1.3], [0, 1, side * 1.3]]), () => PAINT, side < 0);
      const track = Array.from({ length: 49 }, (_, index) => { const turn = (index / 48) * 2 * PI; return [cos(turn) * 0.52 + (cos(turn) > 0 ? 2.75 : -2.75), 0.55 + 0.52 * sin(turn)]; });
      shape.skin([1.18, 1.22, 1.78, 1.82].map(z => track.map(([x, y]) => [x, y, side * z])), () => BLACK, side > 0);
      shape.skin([track.map(([x, y]) => [x, y, side * 1.8]), track.map(([x]) => [x * 0.9, 0.55, side * 1.8])], () => RUBBER, side > 0);
      for (let wheel = -2.7; wheel < 2.9; wheel += 0.9) shape.tube([wheel, 0.52, side * 1.6], [wheel, 0.52, side * 1.86], 0.39, PAINT, 0.36, 22);
      shape.box([-0.2, 1.3, side * 1.6], [6.0, 0.34, 0.5], PAINT);
    }
    shape.tube([-0.5, 1.45, 0], [-0.5, 2.15, 0], 1.35, PAINT, 1.0, 26); shape.ellipsoid([-0.5, 2.14, 0], [1.0, 0.14, 1.0], PAINT); shape.box([-1.75, 1.8, 0], [0.9, 0.5, 1.5], PAINT);
    shape.tube([0.4, 1.82, 0], [3.9, 1.98, 0], 0.11, PAINT, 0.08); shape.tube([3.6, 1.965, 0], [4.05, 1.985, 0], 0.13, BLACK); shape.tube([-0.9, 2.2, 0.45], [-0.9, 2.42, 0.45], 0.3, BLACK, 0.26, 18);
    return { ...shape.finish(-0.3), size: [7.2, 2.5, 3.7] };
  }

  function plane() {
    const shape = mesh();
    shape.ellipsoid([0, 1.25, 0], [3.4, 0.52, 0.52], PAINT); shape.ellipsoid([1.15, 1.6, 0], [0.85, 0.36, 0.34], GLASS);
    const wing = (x, y, span, chord, sweep, lift = 0) => { for (const side of [1, -1]) {
      const at = (dx, z, up) => [x + dx, y + up + lift * z, side * z];
      const tip = span;
      shape.skin([[at(chord / 2, 0, 0), at(0, 0, 0.09), at(-chord / 2, 0, 0)], [at(chord / 2 - sweep, tip, 0), at(-sweep, tip, 0.03), at(-chord / 4 - sweep, tip, 0)]], () => PAINT, side > 0);
      shape.skin([[at(chord / 2, 0, 0), at(0, 0, -0.05), at(-chord / 2, 0, 0)], [at(chord / 2 - sweep, tip, 0), at(-sweep, tip, -0.02), at(-chord / 4 - sweep, tip, 0)]], () => PAINT, side < 0);
    } };
    wing(0.2, 1.15, 3.1, 1.7, 1.1, 0.03); wing(-2.9, 1.4, 1.2, 0.8, 0.5);
    shape.box([-2.95, 2.0, 0], [0.75, 1.15, 0.07], PAINT, 0.24);
    for (const [x, z] of [[1.9, 0], [-0.4, 0.8], [-0.4, -0.8]]) { shape.tube([x, 0.25, z], [x, 1.1, z], 0.045, METAL); shape.wheel(x, 0.22, z, 0.22, 0.14, 1); }
    return { ...shape.finish(), size: [6.8, 2.6, 5.4] };
  }

  function boat() {
    const shape = mesh();
    const across = Array.from({ length: 49 }, (_, index) => -3 + index / 8);
    for (const side of [1, -1]) {
      shape.skin(across.map(x => {
        const thin = sqrt(max(0.0004, 1 - max(0, (x + 0.6) / 3.61) ** 2.2));
        const rise = 0.42 * max(0, x / 3) ** 2;
        return [[x, 0.2 + rise * 1.6, 0], [x, 0.42 + rise, side * 0.7 * thin], [x, 0.95 + rise * 0.8, side * 1.05 * thin], [x, 1.02 + rise * 0.8, side * 0.98 * thin], [x, 1.02 + rise * 0.8, 0]];
      }), (row, column) => (column === 0 ? BLACK : column === 3 ? (across[row] < -0.2 && across[row] > -2.6 ? BLACK : PAINT) : PAINT), side < 0);
      shape.box([-1.5, 1.16, side * 0.45], [0.6, 0.35, 0.55], RUBBER);
    }
    shape.box([0.12, 1.34, 0], [0.5, 0.5, 1.5], GLASS, 0.3); shape.box([-3.05, 0.95, 0], [0.4, 0.75, 0.42], BLACK);
    return { ...shape.finish(), size: [6.3, 1.7, 2.1] };
  }

  const made = new Map();
  function meshOf(kind, options) {
    const key = `${kind},${Boolean(options.spoiler)},${Boolean(options.police)}`;
    if (!made.has(key)) made.set(key, kind === 'bike' ? bike(options) : kind === 'helicopter' ? helicopter() : kind === 'plane' ? plane() : kind === 'tank' ? tank() : kind === 'boat' ? boat() : car(BODIES[kind] || BODIES.sedan, options));
    return made.get(key);
  }

  // ── Drawing ──
  const VERTEX = `attribute vec3 point; attribute vec3 normal; attribute float kind; uniform mat4 view; uniform mat4 turn;
varying vec3 at; varying vec3 up; varying float what; varying vec3 own;
void main() { vec4 world = turn * vec4(point, 1.0); at = world.xyz; up = mat3(turn[0].xyz, turn[1].xyz, turn[2].xyz) * normal; what = kind; own = point; gl_Position = view * world; }`;
  // The light is the end of the day over the bay: a warm horizon, a violet sky, two soft lamps.
  const FRAGMENT = `precision highp float; varying vec3 at; varying vec3 up; varying float what; varying vec3 own;
uniform vec3 eye; uniform vec3 colour; uniform vec4 finish; uniform vec3 second; uniform sampler2D plate; uniform vec3 plates; uniform vec4 seams; uniform vec2 sill;
float lamp(vec3 d, vec3 c, float wide, float tall) { vec3 q = d - c * dot(d, c); return dot(d, c) > 0.0 ? smoothstep(wide, wide * 0.72, abs(q.x)) * smoothstep(tall, tall * 0.6, abs(q.z)) : 0.0; }
vec3 sky(vec3 d) { float h = d.y; vec3 low = mix(vec3(0.10, 0.09, 0.14), vec3(1.0, 0.52, 0.36), smoothstep(-0.06, 0.03, h));
  vec3 c = mix(low, vec3(0.62, 0.30, 0.56), smoothstep(0.02, 0.30, h)); c = mix(c, vec3(0.16, 0.18, 0.40), smoothstep(0.22, 0.85, h));
  c += vec3(1.0, 0.95, 0.9) * 1.5 * lamp(d, normalize(vec3(0.0, 1.0, 0.25)), 0.75, 0.10); c += vec3(0.75, 0.9, 1.0) * 0.8 * lamp(d, normalize(vec3(0.1, 0.8, -0.9)), 0.6, 0.08); return c; }
float noise(vec3 p) { return fract(sin(dot(floor(p), vec3(12.9898, 78.233, 37.719))) * 43758.5453); }
void main() {
  vec3 n = normalize(up); vec3 v = normalize(eye - at); bool behind = dot(n, v) < 0.0; if (behind) n = -n;
  float facing = clamp(dot(n, v), 0.0, 1.0); vec3 r = reflect(-v, n); vec3 mirror = sky(r);
  float key = max(0.0, dot(n, normalize(vec3(0.35, 0.8, 0.55)))); float fill = 0.5 + 0.5 * n.y;
  vec3 light = vec3(1.0, 0.93, 0.86) * key * 0.95 + mix(vec3(0.20, 0.16, 0.24), vec3(0.42, 0.40, 0.55), fill);
  float ground = smoothstep(0.0, 0.5, at.y) * 0.45 + 0.55; vec3 c; int k = int(what + 0.5);
  if (k == 0) {
    // finish: metal, gloss, flakes, flip
    vec3 tint = mix(colour, second, finish.w * smoothstep(0.25, 0.95, 1.0 - facing));
    float spark = finish.z * 0.6 * pow(noise(own * 300.0), 22.0) * (0.4 + 1.6 * key);
    float shine = mix(0.04, 0.10, finish.y) + (1.0 - 0.04) * pow(1.0 - facing, 5.0);
    c = tint * light * (1.0 - 0.55 * finish.x) + tint * mirror * finish.x * 1.15 + mirror * shine * finish.y + spark * mix(tint, vec3(1.0), 0.6);
    c += finish.y * pow(max(0.0, dot(r, normalize(vec3(0.35, 0.8, 0.55)))), 180.0) * 1.4; c *= ground;
    // The lines of the doors and of the hood.
    vec3 gap = abs(vec3(own.x) - seams.xyz); float side = smoothstep(0.5, 0.75, abs(n.z)) + step(own.y, sill.y - 0.09) * step(abs(up.y), 0.6);
    float line = max(max(smoothstep(0.011, 0.004, gap.x), smoothstep(0.011, 0.004, gap.y)), smoothstep(0.011, 0.004, gap.z)) * min(side, 1.0) * step(sill.x, own.y);
    line = max(line, smoothstep(0.010, 0.004, abs(abs(own.z) - seams.w)) * step(seams.x + 0.12, own.x) * smoothstep(0.7, 0.9, n.y));
    c *= 1.0 - 0.78 * line;
  } else if (k == 1) c = vec3(0.02, 0.03, 0.045) + mirror * (0.10 + 0.75 * pow(1.0 - facing, 3.0));
  else if (k == 2) c = vec3(0.055) * light + mirror * 0.015;
  else if (k == 3) c = vec3(0.72) * mirror * 0.85 + vec3(0.12) * light;
  else if (k == 4) c = vec3(0.75, 0.85, 1.0) * (0.75 + 0.5 * facing) + mirror * 0.2;
  else if (k == 5) c = vec3(0.95, 0.07, 0.08) * (0.65 + 0.6 * facing) + mirror * 0.08;
  else if (k == 7 && !behind) { float a = clamp((own.z / 0.26 * (own.x > 0.0 ? -1.0 : 1.0) + 1.0) * 0.5, 0.0, 1.0); float b = clamp((own.y - (own.x > 0.0 ? plates.x : plates.y) + 0.07) / 0.14, 0.0, 1.0); c = texture2D(plate, vec2(a, 1.0 - b)).rgb * (0.55 + 0.6 * light); }
  else if (k == 9) { float steel = dot(mirror, vec3(0.34)); c = (vec3(0.13, 0.135, 0.15) * light + vec3(0.92, 0.96, 1.05) * steel * (0.16 + 0.40 * pow(1.0 - facing, 3.0))) * (0.96 + 0.08 * noise(own * 90.0)); }
  else if (k == 13) { float steel = dot(mirror, vec3(0.34)); c = vec3(0.40, 0.41, 0.43) * light + vec3(0.9, 0.95, 1.0) * steel * 0.50; }
  else if (k == 14) c = vec3(0.062, 0.064, 0.07) * light + vec3(dot(mirror, vec3(0.34))) * (0.035 + 0.16 * pow(1.0 - facing, 4.0));
  else if (k == 10) { float grain = 0.5 + 0.5 * sin(own.y * 62.0 + 2.2 * sin(own.x * 1.1 + own.y * 3.0) + 0.8 * sin(own.x * 5.0)); c = mix(vec3(0.20, 0.085, 0.035), vec3(0.27, 0.12, 0.05), grain) * light + mirror * (0.03 + 0.20 * pow(1.0 - facing, 4.0)); }
  else if (k == 11) c = vec3(0.075, 0.075, 0.08) * light * (0.86 + 0.2 * step(0.5, fract(own.y * 9.0 + own.x * 3.0))) + mirror * 0.02;
  else if (k == 12) c = vec3(0.95, 0.62, 0.16) * (0.35 + 0.65 * light) + mirror * 0.25;
  else if (k == 8) c = vec3(0.1, 0.3, 1.0) * (0.75 + 0.6 * facing) + mirror * 0.08;
  else c = vec3(0.035) * light + mirror * (0.02 + 0.12 * pow(1.0 - facing, 4.0));
  c = c / (1.0 + max(max(c.r, c.g), c.b) * 0.22); gl_FragColor = vec4(pow(clamp(c * 1.12, 0.0, 1.0), vec3(1.0 / 1.35)), 1.0);
}`;
  // The floor: a soft shadow under the vehicle, and the paint in it.
  const FLOOR_VERTEX = 'attribute vec2 spot; uniform mat4 view; uniform vec3 size; varying vec2 at; void main() { at = spot; gl_Position = view * vec4(spot.x * size.x, 0.0, spot.y * size.y, 1.0); }';
  const FLOOR_FRAGMENT = `precision highp float; varying vec2 at; uniform vec2 turned; uniform vec3 size; uniform vec2 body;
void main() { vec2 p = at * size.xy; vec2 q = vec2(p.x * turned.x + p.y * turned.y, -p.x * turned.y + p.y * turned.x); vec2 d = max(abs(q) - body * 0.5 + 0.35, 0.0);
  float shade = exp(-dot(d, d) * 2.6); gl_FragColor = vec4(0.0, 0.0, 0.02, 0.62 * shade); }`;

  const multiply = (a, b) => { const out = new Float32Array(16); for (let i = 0; i < 4; i += 1) for (let j = 0; j < 4; j += 1) for (let k = 0; k < 4; k += 1) out[i * 4 + j] += b[i * 4 + k] * a[k * 4 + j]; return out; };

  const colourOf = text => [1, 3, 5].map(at => (parseInt(String(text).slice(at, at + 2), 16) / 255) ** 2.0);

  // Function = Painter
  // One WebGL context draws every vehicle of the page.
  let shared;
  function painter() {
    if (shared !== undefined) return shared;
    shared = null;
    const canvas = root?.document?.createElement('canvas');
    let gl: any = null;
    try { gl = canvas?.getContext?.('webgl', { antialias: true, alpha: true, preserveDrawingBuffer: true, premultipliedAlpha: false }); } catch { /* no 3D here */ }
    if (!gl || !gl.getExtension('OES_element_index_uint')) return shared;
    const program = (vertex, fragment) => {
      const made = gl.createProgram();
      for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
        const part = gl.createShader(kind);
        gl.shaderSource(part, source);
        gl.compileShader(part);
        if (!gl.getShaderParameter(part, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(part));
        gl.attachShader(made, part);
      }
      gl.linkProgram(made);
      const at: any = {};
      return { made, spot: name => (at[name] ??= gl.getUniformLocation(made, name)), attribute: name => gl.getAttribLocation(made, name) };
    };
    let body;
    let floor;
    try { body = program(VERTEX, FRAGMENT); floor = program(FLOOR_VERTEX, FLOOR_FRAGMENT); } catch { return shared; }
    const square = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, square);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    const kept = new Map();
    const buffers = mesh => {
      if (!kept.has(mesh)) {
        const fill = (kind, data) => { const buffer = gl.createBuffer(); gl.bindBuffer(kind, buffer); gl.bufferData(kind, data, gl.STATIC_DRAW); return buffer; };
        kept.set(mesh, { points: fill(gl.ARRAY_BUFFER, mesh.points), normals: fill(gl.ARRAY_BUFFER, mesh.normals), kinds: fill(gl.ARRAY_BUFFER, mesh.kinds), faces: fill(gl.ELEMENT_ARRAY_BUFFER, mesh.faces) });
      }
      return kept.get(mesh);
    };
    const texture = gl.createTexture();
    let written = null;

    // The plate, written as the player typed it.
    function writePlate(text) {
      if (written === text) return;
      written = text;
      const board = root.document.createElement('canvas');
      [board.width, board.height] = [256, 64];
      const pen = board.getContext('2d');
      if (!pen) return;
      const back = pen.createLinearGradient(0, 0, 0, 64);
      back.addColorStop(0, '#f7f2ea'); back.addColorStop(1, '#ffd9c2');
      pen.fillStyle = back; pen.fillRect(0, 0, 256, 64);
      pen.fillStyle = '#ff7a59'; pen.beginPath(); pen.arc(128, 36, 13, 0, 2 * PI); pen.fill();
      pen.fillStyle = '#1c2340'; pen.font = '700 44px "Arial Narrow", Arial, sans-serif'; pen.textAlign = 'center'; pen.textBaseline = 'middle';
      const letters = String(text).padEnd(8).slice(0, 8);
      for (let index = 0; index < 8; index += 1) pen.fillText(letters[index], 20 + index * 31, 35);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, board);
      for (const [name, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, name, value);
    }

    // Draws a vehicle in a canvas of the page.
    function draw(target, look, { turn = -0.62, tilt = 0.22, near = 1 } = {}) {
      const [width, height] = [target.width, target.height];
      if (!width || !height) return;
      if (canvas.width !== width || canvas.height !== height) { canvas.width = width; canvas.height = height; }
      const kind = look.shape ? '' : bodyOf(look);
      const shape = look.shape || meshOf(kind, look);
      const [l, h, w] = shape.size;
      const reach = hypot(l, w) / 2;
      const lens = 3.4;
      const away = max(reach * lens / (width / height) * 1.04, h * lens * 0.8) / near + reach * 0.35;
      const middle = h * 0.46;
      const eye = [0, middle + away * sin(tilt), away * cos(tilt)];
      const [s, c] = [sin(tilt), cos(tilt)];
      const look3 = [1, 0, 0, 0, 0, c, s, 0, 0, -s, c, 0, 0, -(eye[1] * c - eye[2] * s), -(eye[1] * s + eye[2] * c), 1];
      const [close, far] = [0.2, 60];
      const project = [lens * height / width, 0, 0, 0, 0, lens, 0, 0, 0, 0, (far + close) / (close - far), -1, 0, 0, (2 * far * close) / (close - far), 0];
      const view = multiply(project, look3);
      const world = [cos(turn), 0, -sin(turn), 0, 0, 1, 0, 0, sin(turn), 0, cos(turn), 0, 0, 0, 0, 1];
      gl.viewport(0, 0, width, height); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

      gl.useProgram(floor.made); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND);
      gl.uniformMatrix4fv(floor.spot('view'), false, view); gl.uniform3f(floor.spot('size'), reach * (look.shape ? 2.8 : 1.7), reach * (look.shape ? 2.8 : 1.7), 0);
      gl.uniform2f(floor.spot('turned'), cos(turn), -sin(turn)); gl.uniform2f(floor.spot('body'), kind === 'helicopter' ? 4 : l, kind === 'plane' ? 1.6 : w);
      gl.bindBuffer(gl.ARRAY_BUFFER, square);
      const spot = floor.attribute('spot');
      gl.enableVertexAttribArray(spot); gl.vertexAttribPointer(spot, 2, gl.FLOAT, false, 0, 0); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); gl.disableVertexAttribArray(spot);

      writePlate(look.plate || '');
      const data = buffers(shape);
      const spec = BODIES[kind];
      const paint = look.paint || [0, 1, 0, 0];
      gl.useProgram(body.made); gl.enable(gl.DEPTH_TEST);
      gl.uniformMatrix4fv(body.spot('view'), false, view); gl.uniformMatrix4fv(body.spot('turn'), false, new Float32Array(world)); gl.uniform3f(body.spot('eye'), eye[0], eye[1], eye[2]);
      gl.uniform3fv(body.spot('colour'), colourOf(look.colour || '#e5484d')); gl.uniform3fv(body.spot('second'), colourOf(look.second || '#3a7bff')); gl.uniform4fv(body.spot('finish'), paint);
      gl.uniform3f(body.spot('plates'), spec ? mix(spec.b, spec.nose, 0.36) : 0, spec ? mix(spec.b, spec.tail, 0.5) : 0.62, 0);
      const doors = spec && !spec.box ? [spec.cowl - 0.12, mix(spec.roofFront, spec.roofBack, spec.l > 4.6 && !spec.bed ? 0.36 : 0.62), spec.bed ? spec.rear : spec.l > 4.6 ? spec.back + spec.r * 1.45 : 99] : [99, 99, 99];
      gl.uniform4f(body.spot('seams'), doors[0], doors[1], doors[2], spec ? spec.w * 0.36 : 99); gl.uniform2f(body.spot('sill'), spec ? spec.b + 0.16 : 0, spec ? spec.belt : 0);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, texture); gl.uniform1i(body.spot('plate'), 0);
      for (const [name, buffer, size] of [['point', data.points, 3], ['normal', data.normals, 3], ['kind', data.kinds, 1]]) {
        const place = body.attribute(name);
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer); gl.enableVertexAttribArray(place); gl.vertexAttribPointer(place, size, gl.FLOAT, false, 0, 0);
      }
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, data.faces); gl.drawElements(gl.TRIANGLES, shape.faces.length, gl.UNSIGNED_INT, 0);
      const pen = target.getContext('2d');
      pen.clearRect(0, 0, width, height); pen.drawImage(canvas, 0, 0);
      // Where a point of the shape is on the picture, from 0 to 1.
      return ([x, y, z]) => {
        const all = multiply(view, world);
        const [right, up, , deep] = [0, 1, 2, 3].map(row => all[row] * x + all[4 + row] * y + all[8 + row] * z + all[12 + row]);
        return [0.5 + right / deep / 2, 0.5 - up / deep / 2];
      };
    }
    shared = { draw };
    return shared;
  }

  // Function = Picture
  // A still vehicle, for the lists. Drawn once it can be seen.
  function picture(document, look, className = 'se-car-picture') {
    const canvas = document.createElement('canvas');
    canvas.className = className;
    [canvas.width, canvas.height] = [264, 150];
    canvas.setAttribute('aria-hidden', 'true');
    const show = () => painter()?.draw(canvas, look, { turn: -0.62, tilt: 0.2 });
    if (root?.IntersectionObserver) {
      const watch = new root.IntersectionObserver(seen => { if (seen.some(entry => entry.isIntersecting)) { watch.disconnect(); show(); } });
      watch.observe(canvas);
    } else show();
    return canvas;
  }

  // Function = Viewer
  // The vehicle on its turntable: it turns on its own until the player takes it.
  function viewer(document, look, after: any = null, turn = -0.62, near = 1) {
    const canvas = document.createElement('canvas');
    canvas.className = 'se-car-stage';
    canvas.tabIndex = 0;
    canvas.setAttribute('role', 'img');
    const state = { turn, tilt: 0.17, near, spin: !root?.matchMedia?.('(prefers-reduced-motion: reduce)').matches, look, last: 0 };
    const draw = () => {
      const scale = min(2, root?.devicePixelRatio || 1);
      const [width, height] = [Math.round(canvas.clientWidth * scale), Math.round(canvas.clientHeight * scale)];
      if (width && (canvas.width !== width || canvas.height !== height)) { canvas.width = width; canvas.height = height; }
      const place = painter()?.draw(canvas, state.look, state);
      if (place) after?.(place);
    };
    const step = now => {
      if (!canvas.isConnected) return;
      if (state.spin && now - state.last > 30) { state.turn += min(0.03, (now - state.last) / 1000 * 0.35); state.last = now; draw(); }
      if (state.spin) root.requestAnimationFrame(step);
    };
    canvas.addEventListener('pointerdown', event => {
      state.spin = false;
      canvas.setPointerCapture?.(event.pointerId);
      const start = { x: event.clientX, y: event.clientY, turn: state.turn, tilt: state.tilt };
      const move = next => { state.turn = start.turn + (next.clientX - start.x) / 140; state.tilt = clamp(start.tilt + (next.clientY - start.y) / 300, 0.02, 1.2); draw(); };
      const end = () => { canvas.removeEventListener('pointermove', move); canvas.removeEventListener('pointerup', end); canvas.removeEventListener('pointercancel', end); };
      canvas.addEventListener('pointermove', move); canvas.addEventListener('pointerup', end); canvas.addEventListener('pointercancel', end);
    });
    canvas.addEventListener('wheel', event => { event.preventDefault(); state.near = clamp(state.near * (event.deltaY < 0 ? 1.08 : 0.93), 0.7, 2.4); draw(); }, { passive: false });
    canvas.addEventListener('keydown', event => {
      const move = { ArrowLeft: -0.2, ArrowRight: 0.2 }[event.key];
      if (move === undefined) return;
      event.preventDefault(); state.spin = false; state.turn += move; draw();
    });
    root?.requestAnimationFrame?.(now => { state.last = now; draw(); step(now); });
    return { canvas, state, draw, show: next => { state.look = next; canvas.setAttribute('aria-label', `${next.name}, in 3D`); draw(); }, works: () => Boolean(painter()) };
  }

  return { viewer, picture, bodyOf, meshOf, mesh, works: () => Boolean(painter()) };
});
