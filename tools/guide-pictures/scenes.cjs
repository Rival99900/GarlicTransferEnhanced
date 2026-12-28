// The moving pictures of the guides: each scene is an SVG drawn for a time t
// (seconds). No words in them: the app writes the words over the picture, in
// the language of the person (src/enhanced/ps5_guide.ts knows where).
const W = 640;
const H = 360;

// ---- Time ----

const clamp = value => Math.max(0, Math.min(1, value));
const ease = value => { const x = clamp(value); return x * x * (3 - 2 * x); };
/** 0 before a, 1 after b, smooth between. */
const part = (t, a, b) => ease((t - a) / (b - a));
const mix = (a, b, x) => a + (b - a) * x;
/** Comes in at a, leaves at d. */
const during = (t, a, d, fade = 0.25) => part(t, a, a + fade) * (1 - part(t, d - fade, d));
/** Goes up and down once, from `start`. */
const pulse = (t, start, length = 0.5) => {
  const go = (t - start) / length;
  return go < 0 || go > 1 ? 0 : Math.sin(go * Math.PI);
};

// ---- Shapes ----

const at = (x, y, body, more = '') => `<g transform="translate(${x.toFixed(2)} ${y.toFixed(2)})${more}">${body}</g>`;

const DEFS = `<defs>
<linearGradient id="back" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#16243a"/><stop offset="1" stop-color="#0c1422"/></linearGradient>
<linearGradient id="screen" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#1f4a86"/><stop offset=".55" stop-color="#122c57"/><stop offset="1" stop-color="#0b1c3b"/></linearGradient>
<linearGradient id="shell" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#cfd8e6"/><stop offset=".5" stop-color="#f5f8fc"/><stop offset="1" stop-color="#b4c0d2"/></linearGradient>
<linearGradient id="metal" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f3f6fb"/><stop offset="1" stop-color="#bcc8d9"/></linearGradient>
<linearGradient id="skin" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffd9b8"/><stop offset="1" stop-color="#eeb184"/></linearGradient>
<radialGradient id="glow"><stop offset="0" stop-color="#58b0ff" stop-opacity=".7"/><stop offset="1" stop-color="#58b0ff" stop-opacity="0"/></radialGradient>
<radialGradient id="glowGreen"><stop offset="0" stop-color="#55d98d" stop-opacity=".6"/><stop offset="1" stop-color="#55d98d" stop-opacity="0"/></radialGradient>
</defs>`;

const check = (x, y, size, shown) => shown <= 0 ? '' : at(x, y, `<circle r="${size}" fill="#22a35f"/>
<circle r="${size}" fill="none" stroke="#eafff3" stroke-width="${size * 0.1}"/>
<path d="M${-size * 0.45} ${size * 0.02}l${size * 0.32} ${size * 0.34}l${size * 0.58} ${-size * 0.66}" fill="none" stroke="#fff" stroke-width="${size * 0.2}" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="${size * 2}" stroke-dashoffset="${size * 2 * (1 - shown)}"/>`,
` scale(${(0.6 + 0.4 * shown + 0.12 * Math.sin(shown * Math.PI)).toFixed(3)})`);

const power = (size, color, width = 0.16) => `<g fill="none" stroke="${color}" stroke-width="${size * width}" stroke-linecap="round">
<path d="M${-size * 0.5} ${-size * 0.38}a${size * 0.66} ${size * 0.66} 0 1 0 ${size} 0"/><path d="M0 ${-size * 0.72}V${-size * 0.08}"/></g>`;

/** A television: what is drawn inside is cut to its 472 x 266 screen. */
const tv = (x, y, scale, inside) => at(x, y, `<ellipse cx="0" cy="166" rx="150" ry="8" fill="#000" opacity=".35"/>
<path d="M-70 158h140l14 9h-168z" fill="#33415a"/><rect x="-10" y="140" width="20" height="20" fill="#2a374e"/>
<rect x="-246" y="-143" width="492" height="286" rx="13" fill="#2a374e" stroke="#44546f" stroke-width="1.5"/>
<svg x="-236" y="-133" width="472" height="266" viewBox="0 0 472 266"><rect width="472" height="266" fill="url(#screen)"/>${inside}</svg>`, ` scale(${scale})`);

/** Our console: a plain upright box with a strip of light and its power button. */
const box = (x, y, scale, { light = '#5db4ff', button = 0, strength = 1 } = {}) => at(x, y, `<ellipse cx="0" cy="112" rx="62" ry="8" fill="#000" opacity=".4"/>
<rect x="-46" y="102" width="92" height="9" rx="4.5" fill="#33415a"/><rect x="-38" y="-106" width="76" height="210" rx="12" fill="url(#shell)"/>
<rect x="-13" y="-106" width="26" height="210" fill="#141c2b"/><rect x="-16" y="-104" width="3" height="206" rx="1.5" fill="${light}" opacity="${strength}"/>
<rect x="13" y="-104" width="3" height="206" rx="1.5" fill="${light}" opacity="${strength}"/><rect x="-4" y="-78" width="8" height="70" rx="3" fill="#05080e"/>
<circle cx="0" cy="72" r="${7.5 - button}" fill="#2c3a53" stroke="#8fa3c2" stroke-width="1.4"/>${at(0, 73, power(6.5, light))}`, ` scale(${scale})`);

const laptop = (x, y, scale, inside = '') => at(x, y, `<ellipse cx="0" cy="66" rx="92" ry="7" fill="#000" opacity=".35"/>
<rect x="-66" y="-56" width="132" height="92" rx="7" fill="#2a374e" stroke="#44546f" stroke-width="1.5"/><rect x="-59" y="-49" width="118" height="78" rx="3" fill="#0f1a2c"/>${inside}
<path d="M-66 38h132l20 22a4 4 0 0 1-3 5h-166a4 4 0 0 1-3-5z" fill="#5a6b88"/><path d="M-60 43h120l9 10h-138z" fill="#36455f"/><rect x="-16" y="56" width="32" height="4" rx="2" fill="#7d8fae"/>`, ` scale(${scale})`);

/** Our garlic, very small: it is how the app shows itself. */
const garlic = (x, y, scale) => at(x, y, `<path d="M0-20c2 7 14 9 14 21 0 9-6 14-14 14s-14-5-14-14c0-12 12-14 14-21z" fill="#f7f1e6"/>
<path d="M0-12c-2 8-5 14-5 25M0-12c2 8 5 14 5 25" fill="none" stroke="#d3c4a6" stroke-width="1.4"/><path d="M0-19c-1-5 2-8 6-9" fill="none" stroke="#6fbf5b" stroke-width="3" stroke-linecap="round"/>
<circle cx="-4.5" cy="2" r="1.5" fill="#4b3d2a"/><circle cx="4.5" cy="2" r="1.5" fill="#4b3d2a"/><path d="M-3 6q3 2.5 6 0" fill="none" stroke="#4b3d2a" stroke-width="1.3" stroke-linecap="round"/>`, ` scale(${scale})`);

/** A hand that points to the left, the tip of its finger at 0, 0. */
const hand = (x, y, scale) => at(x, y, `<g stroke="#c98a5c" stroke-width="2" stroke-linejoin="round">
<path d="M9-10h70c8-9 18-14 32-14h30v72h-34c-14 0-24-3-30-9-8 0-12-4-12-9-6-1-9-6-8-11-5-2-7-6-5-10H9A10 10 0 0 1 9-10z" fill="url(#skin)"/>
<path d="M52 9h26M57 20h22M66 30h16" fill="none" stroke-linecap="round"/><path d="M4-5a9 9 0 0 0 0 9h7a10 10 0 0 0 0-9z" fill="#ffe9d8" stroke="none"/></g>
<path d="M139-30h46v84h-46a6 6 0 0 1-6-6v-72a6 6 0 0 1 6-6z" fill="#2f73c9"/><path d="M139-30h9v84h-9a6 6 0 0 1-6-6v-72a6 6 0 0 1 6-6z" fill="#4c93ec"/>`, ` scale(${scale})`);

const waves = (x, y, t, color = '#ffd15c') => [0, 1, 2].map(line => {
  const go = (t * 1.6 + line / 3) % 1;
  const size = 12 + go * 26;
  return at(x, y, `<path d="M0 ${-size}A${size} ${size} 0 0 1 0 ${size}" fill="none" stroke="${color}" stroke-width="4.5" stroke-linecap="round" opacity="${(1 - go) * 0.95}"/>`);
}).join('');

const note = (x, y, size) => at(x, y, `<path d="M-6 8V-12L10-16V4" fill="none" stroke="#ffd15c" stroke-width="3.5" stroke-linejoin="round"/>
<ellipse cx="-10" cy="9" rx="5.5" ry="4.2" fill="#ffd15c"/><ellipse cx="6" cy="5" rx="5.5" ry="4.2" fill="#ffd15c"/>`, ` scale(${size})`);

const file = (x, y, scale, opacity = 1) => at(x, y, `<g opacity="${opacity}"><path d="M-11-14h14l8 8v20h-22z" fill="#eaf3ff"/><path d="M3-14v8h8z" fill="#a9c9f2"/>
<path d="M-6-1h12M-6 4h12M-6 9h8" stroke="#4a86cf" stroke-width="2" stroke-linecap="round"/></g>`, ` scale(${scale})`);

/** Files that go from one place to the other, for ever. */
const flight = (t, [x1, y1], [x2, y2], bend = -46, count = 4, speed = 0.42) => Array.from({ length: count }, (_, line) => {
  const go = (t * speed + line / count) % 1;
  const lift = Math.sin(go * Math.PI);
  return file(mix(x1, x2, go), mix(y1, y2, go) + lift * bend, 0.95, Math.min(1, lift * 3));
}).join('');

// ---- What the screen of the PS5 shows ----

const focus = (x, y, w, h, t, r = 9) => `<rect x="${x - 4}" y="${y - 4}" width="${w + 8}" height="${h + 8}" rx="${r + 3}" fill="none" stroke="#fff" stroke-opacity="${0.82 + 0.18 * Math.sin(t * 5)}" stroke-width="3"/>`;

const COLORS = ['#f2a65a', '#4fb286', '#b278e0', '#e06377', '#4aa3ff', '#e7c94f'];
const tiles = t => COLORS.map((color, line) => {
  const size = line ? 46 : 58;
  const left = 34 + line * 60 + (line ? 14 : 0);
  const top = line ? 58 : 46;
  return `<rect x="${left}" y="${top}" width="${size}" height="${size}" rx="9" fill="${color}" opacity="${line ? 0.72 : 1}"/>
<path d="M${left + size * 0.2} ${top + size * 0.72}l${size * 0.22}-${size * 0.34} ${size * 0.16} ${size * 0.18} ${size * 0.1}-${size * 0.1} ${size * 0.16} ${size * 0.26}z" fill="#fff" opacity=".5"/>${line ? '' : focus(left, top, size, size, t)}`;
}).join('');

const home = t => `<circle cx="20" cy="20" r="6" fill="#fff" opacity=".9"/><rect x="34" y="16" width="44" height="7" rx="3.5" fill="#fff" opacity=".85"/><rect x="88" y="16" width="38" height="7" rx="3.5" fill="#fff" opacity=".35"/>
<rect x="400" y="15" width="34" height="9" rx="4.5" fill="#fff" opacity=".5"/><circle cx="450" cy="20" r="8" fill="#ffcf8a"/>${tiles(t)}
<rect x="34" y="128" width="150" height="16" rx="5" fill="#fff" opacity=".85"/><rect x="34" y="154" width="230" height="8" rx="4" fill="#fff" opacity=".32"/><rect x="34" y="170" width="196" height="8" rx="4" fill="#fff" opacity=".32"/>
<rect x="34" y="196" width="104" height="30" rx="15" fill="#fff" opacity=".92"/><path d="M80 204l12 7-12 7z" fill="#122c57"/>`;

const ICONS = {
  gear: '<circle r="6.5" fill="none" stroke="#fff" stroke-width="3"/><path d="M0-12v4M0 8v4M-12 0h4M8 0h4M-8.5-8.5l3 3M5.5 5.5l3 3M8.5-8.5l-3 3M-5.5 5.5l-3 3" stroke="#fff" stroke-width="3" stroke-linecap="round"/>',
  system: '<rect x="-7" y="-12" width="14" height="24" rx="3" fill="none" stroke="#fff" stroke-width="3"/><path d="M0-6v6" stroke="#fff" stroke-width="3" stroke-linecap="round"/><circle cy="7" r="1.6" fill="#fff"/>',
  disc: '<circle r="11" fill="none" stroke="#fff" stroke-width="3"/><circle r="3" fill="#fff"/>',
  move: '<path d="M-11-5H8M3-10l6 5-6 5M11 6H-8M-3 1l-6 5 6 5" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>',
};

/** A line of a menu. Its words are written by the app at x 84. */
const row = (y, icon, lit, t, done = 0) => `<rect x="30" y="${y}" width="412" height="42" rx="9" fill="#fff" opacity="${0.09 + lit * 0.17}"/>${at(57, y + 21, ICONS[icon], ' scale(.92)')}${lit > 0.5 ? focus(30, y, 412, 42, t) : ''}${check(418, y + 21, 10, done)}`;

/** The button of a controller, pressed when go is near 1. */
const press = (x, y, go) => at(x, y, `<circle r="25" fill="#0f1828" stroke="#44546f" stroke-width="2"/><circle r="${17 - go * 2.5}" fill="${go > 0.5 ? '#4aa3ff' : '#26354f'}" stroke="#9fb3d3" stroke-width="2"/>
<path d="M-6 0l4.5 5L7-5.5" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>${go > 0.02 ? `<circle r="${17 + go * 20}" fill="none" stroke="#4aa3ff" stroke-width="3" opacity="${1 - go}"/>` : ''}`);

// ---- Scenes: [seconds, drawing] ----

const SCENES = {
  // A menu closes, and the PS5 is on its home screen.
  home: [3.6, t => {
    const gone = part(t, 0.7, 1.3) * (1 - part(t, 3.35, 3.6));
    const lines = [0, 1, 2, 3].map(line => `<rect x="118" y="${50 + line * 45}" width="236" height="33" rx="7" fill="#fff" opacity="${line ? 0.1 : 0.24}"/>`).join('');
    const menu = `<g opacity="${1 - gone}" transform="translate(0 ${gone * 190})"><rect x="96" y="26" width="280" height="214" rx="12" fill="#1a2740" stroke="#5a6f94" stroke-width="1.5"/>${lines}</g>`;
    return tv(320, 172, 1.04, `${home(t)}<rect width="472" height="266" fill="#050a14" opacity="${0.55 * (1 - gone)}"/>${menu}`)
      + check(536, 78, 30, part(t, 1.35, 1.75) * (1 - part(t, 3.35, 3.55)));
  }],

  // The finger presses the button until it beeps.
  press: [3.2, t => {
    const near = part(t, 0.25, 0.85) * (1 - part(t, 2.85, 3.2));
    const down = part(t, 0.85, 1.05) * (1 - part(t, 2.75, 2.9));
    const beep = during(t, 1.55, 2.8, 0.15);
    const size = 62 - down * 6;
    const round = 2 * Math.PI * (size + 11);
    return box(138, 172, 1.24, { button: down * 1.5, strength: 0.35 + down * 0.65 })
      + '<path d="M150 262L262 84M150 270L262 282" stroke="#4aa3ff" stroke-width="2" stroke-dasharray="6 6" opacity=".55"/>'
      + at(362, 180, `<circle r="122" fill="#111b2c" stroke="#4aa3ff" stroke-width="4"/><circle r="112" fill="url(#metal)" opacity=".96"/><circle r="${size + 16}" fill="#8b9bb5" opacity=".5"/>
<circle r="${size}" fill="#22304a" stroke="#0e1726" stroke-width="4"/>${power(size * 0.52, down > 0.5 ? '#6cc0ff' : '#9db3d3')}
<circle r="${size + 11}" fill="none" stroke="#ffd15c" stroke-width="8" stroke-linecap="round" stroke-dasharray="${round}" stroke-dashoffset="${round * (1 - part(t, 1.05, 1.6))}" transform="rotate(-90)" opacity="${down}"/>`)
      + (beep > 0 ? `<g opacity="${beep}">${waves(500, 92, t)}${note(494, 60, 1.25)}${note(560, 118, 0.9 + 0.1 * Math.sin(t * 20))}</g>` : '')
      + hand(mix(668, 392, near) - down * 14, mix(330, 214, near) - down * 10, 1.15);
  }],

  // The finger leaves, the console talks to the PC.
  release: [3.6, t => {
    const away = part(t, 0.15, 0.8);
    const talk = during(t, 0.95, 3.6, 0.3);
    return `<ellipse cx="150" cy="176" rx="130" ry="150" fill="url(#glow)" opacity="${talk * (0.72 + 0.18 * Math.sin(t * 4))}"/>`
      + box(150, 172, 1.24, { light: talk > 0.3 ? '#ffffff' : '#5db4ff' })
      + (talk > 0 ? `<g opacity="${talk}">${flight(t, [206, 158], [414, 160], -58)}</g>` : '')
      + laptop(486, 184, 1.25, `<g opacity="${talk}">${garlic(0, -12, 1.1)}<rect x="-38" y="14" width="76" height="6" rx="3" fill="#2a3a55"/><rect x="-38" y="14" width="${76 * part(t, 1, 3.3)}" height="6" rx="3" fill="#4cc38a"/></g>`)
      + (away < 1 ? hand(mix(168, 420, away), mix(262, 350, away), 0.85) : '')
      + check(212, 74, 26, part(t, 0.75, 1.1) * (1 - part(t, 3.4, 3.6)));
  }],

  // Settings, System, System Software, Data Transfer.
  path: [6, t => tv(320, 172, 1.04, ['gear', 'system', 'disc', 'move'].map((icon, line) => {
    const start = 0.25 + line * 1.3;
    const leave = part(t, 5.75, 6);
    return row(18 + line * 58, icon, during(t, start, line === 3 ? 5.9 : start + 1.3, 0.18), t, part(t, start + 0.95, start + 1.2) * (1 - leave));
  }).join('')) + press(590, 304, Math.max(...[0, 1, 2, 3].map(line => pulse(t, 1.05 + line * 1.3, 0.4))))],

  // The list of the consoles: the one of the app is chosen.
  choose: [3.6, t => {
    const on = part(t, 0.9, 1.05) * (1 - part(t, 3.45, 3.6));
    const other = (y, lit) => `<rect x="30" y="${y}" width="412" height="56" rx="10" fill="#fff" opacity="${0.08 + lit * 0.12}"/>${at(66, y + 28, ICONS.system, ' scale(1.05)')}<rect x="98" y="${y + 23}" width="126" height="10" rx="5" fill="#fff" opacity=".3"/>${lit > 0.5 ? focus(30, y, 412, 56, t) : ''}`;
    return tv(320, 172, 1.04, `${other(26, 1 - on)}<rect x="30" y="102" width="412" height="66" rx="11" fill="${on > 0.5 ? '#2f7fd6' : '#fff'}" opacity="${0.12 + on * 0.5}"/>${garlic(66, 138, 1.05)}${on > 0.5 ? focus(30, 102, 412, 66, t, 11) : ''}${check(412, 135, 14, part(t, 2.15, 2.5) * (1 - part(t, 3.45, 3.6)))}${other(188, 0)}`)
      + press(590, 304, pulse(t, 1.7, 0.45));
  }],

  // Start transfer, then the saves leave the PC.
  start: [4.4, t => {
    const sent = part(t, 1.3, 1.6) * (1 - part(t, 4.15, 4.4));
    const go = pulse(t, 0.8, 0.45);
    return tv(420, 150, 0.8, `<rect x="86" y="42" width="300" height="12" rx="6" fill="#fff" opacity=".55"/><rect x="126" y="66" width="220" height="8" rx="4" fill="#fff" opacity=".28"/>${at(236, 116, ICONS.move, ` scale(${1.9 + 0.12 * Math.sin(t * 5)})`)}
<rect x="76" y="162" width="320" height="60" rx="30" fill="${go > 0.3 ? '#8cc7ff' : '#fff'}"/>${focus(76, 162, 320, 60, t, 30)}`)
      + laptop(116, 238, 1, garlic(0, -8, 1.3)) + `<g opacity="${sent}">${flight(t, [176, 200], [300, 130], -60)}</g>` + press(590, 304, go);
  }],

  // Both stay on until the end.
  wait: [5, t => {
    const go = part(t, 0.3, 3.7);
    const over = part(t, 3.8, 4.15) * (1 - part(t, 4.85, 5));
    const hands = `<path d="M0 0V-20" stroke="#fff" stroke-width="4" stroke-linecap="round" transform="rotate(${t * 200})"/><path d="M0 0V-13" stroke="#fff" stroke-width="4" stroke-linecap="round" transform="rotate(${t * 17})"/>`;
    return `<ellipse cx="516" cy="170" rx="120" ry="140" fill="url(#${over > 0.5 ? 'glowGreen' : 'glow'})" opacity=".7"/>` + laptop(124, 190, 1.15, garlic(0, -8, 1.35)) + box(516, 166, 1.15, { light: '#ffffff' })
      + (over < 0.5 ? `<g opacity="${1 - over * 2}">${flight(t, [196, 160], [456, 150], -62, 4, 0.5)}</g>` : '')
      + at(320, 206, `<circle r="33" fill="#111b2c" stroke="#7fa6d8" stroke-width="4"/>${hands}<circle r="3.5" fill="#fff"/>`, ` scale(${1 - over})`) + check(320, 206, 38, over)
      + `<rect x="150" y="318" width="340" height="14" rx="7" fill="#23334d"/><rect x="150" y="318" width="${Math.max(14, 340 * go)}" height="14" rx="7" fill="#4cc38a"/>`;
  }],

  // A message on the PS5 that is normal: the pairing is done on the PC.
  expected: [4.2, t => {
    const seen = part(t, 0.2, 0.5) * (1 - part(t, 4, 4.2));
    const good = part(t, 1.7, 2.1) * (1 - part(t, 4, 4.2));
    return tv(248, 156, 0.86, `<rect width="472" height="266" fill="#050a14" opacity="${0.45 * seen}"/><g opacity="${seen}"><rect x="66" y="50" width="340" height="166" rx="14" fill="#1a2740" stroke="#5a6f94" stroke-width="1.5"/>
${at(236, 92, '<circle r="20" fill="#d99a2b"/><path d="M0-10V2" stroke="#fff" stroke-width="5" stroke-linecap="round"/><circle cy="10" r="3" fill="#fff"/>')}</g>`)
      + laptop(524, 250, 1.05, garlic(0, -9, 1.35)) + check(566, 178, 28, good);
  }],
};

function frame(name, t) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">${DEFS}<rect width="${W}" height="${H}" fill="url(#back)"/>${SCENES[name][1](t)}</svg>`;
}
module.exports = { SCENES, frame, W, H };
