// GarlicTransfer Enhanced 0.6.1: the drawings of the Save Editor.
//
// Every drawing is our own: one for each kind of item, and one for each game.
// They are used when an item has no picture (save_editor_pictures). The kind
// comes from the save editor when it knows it (item.icon), or from the category
// and the name of the item.
(function expose(root, build) {
  const api = build();
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorIcons = api;
})(typeof window !== 'undefined' ? window : null, function () {
  const SVG = 'http://www.w3.org/2000/svg';

  // Drawn on 24 x 24. A path that starts with "!" is filled lightly.
  const SHAPES: Record<string, string[]> = {
    sword: ['!M19.5 3.2 21 3l-.2 1.5-9.4 10.2-2.1-2.1z', 'M20.8 3.2 11 13.3M6.6 11.4l6 6M8.9 13.7 4.2 18.4M3.4 17.6l3 3'],
    dagger: ['!M17.6 5.2 19 5l-.2 1.4-6.2 6.9-1.9-1.9z', 'M18.6 5.4 11.9 12M8.4 10.6l5 5M10.4 13.6l-4 4M5.6 16.8l1.6 1.6'],
    thrust: ['M20.8 3.2 9.6 14.4M6.9 12.6a4.6 4.6 0 0 0 4.5 4.5M8.6 15.4 4 20M7.2 11.5l5.3 5.3'],
    curved: ['!M20.6 3.4c.3 5.5-3.3 9.7-8.7 11.8l-1.7-1.7C15.2 11.6 18.9 8.7 20.6 3.4z', 'M20.6 3.4c.3 5.5-3.3 9.7-8.7 11.8M7.3 12.2l4.7 4.7M9.3 14.6 4.5 19.4M3.7 18.6l1.8 1.8'],
    axe: ['!M12.7 3.8c3.9-.9 6.9 1.3 7.7 5.3-2.7.1-4.7 1-6.2 2.9l-3.3-3.3c1.5-1.4 2.1-3 1.8-4.9z', 'M12.7 3.8c3.9-.9 6.9 1.3 7.7 5.3-2.7.1-4.7 1-6.2 2.9l-3.3-3.3c1.5-1.4 2.1-3 1.8-4.9zM13 10.8 4 19.8'],
    hammer: ['!M12.6 4.5l6.9 6.9-3.2 3.2-6.9-6.9z', 'M12.6 4.5l6.9 6.9-3.2 3.2-6.9-6.9zM12 10.6 4 20'],
    fist: ['!M6 11.5V8.3a1.5 1.5 0 0 1 3 0V7a1.5 1.5 0 0 1 3 0v.6a1.5 1.5 0 0 1 3 0v1a1.5 1.5 0 0 1 3 0v5.2c0 3.3-2.4 5.7-5.6 5.7S6 17.6 6 14.2z', 'M6 11.5V8.3a1.5 1.5 0 0 1 3 0M9 11V7a1.5 1.5 0 0 1 3 0v4M12 7.6a1.5 1.5 0 0 1 3 0V11M15 8.6a1.5 1.5 0 0 1 3 0v5.2c0 3.3-2.4 5.7-5.6 5.7S6 17.6 6 14.2v-2.7h5'],
    polearm: ['!M14.5 3.5c3 .2 5.3 2.3 6 6l-4.2-.5-1.3-1.3z', 'M14.5 3.5c3 .2 5.3 2.3 6 6l-4.2-.5-1.3-1.3zM16 8 3.5 20.5M12.8 8.2l3 3'],
    spear: ['!M20.7 3.3l-1.2 5.2-4-4z', 'M20.7 3.3l-1.2 5.2-4-4zM17.4 6.6 3.5 20.5M12.2 9.2l2.6 2.6'],
    bow: ['M7 3.5c7.2 1 12.5 6.3 13.5 13.5M7 3.5l13.5 13.5M4 20 15.5 8.5M4 20v-3.5M4 20h3.5'],
    crossbow: ['M4 8.5c4-3.5 12-3.5 16 0M4 8.5l8 5.5 8-5.5M12 3.5V20M9.5 20h5'],
    catalyst: ['!M17 3.5l3.5 3.5L17 10.5 13.5 7z', 'M17 3.5l3.5 3.5L17 10.5 13.5 7zM14.7 9.3 4 20M20.5 12.5v2M19.5 13.5h2M10 4v2M9 5h2'],
    shield: ['!M12 3l7 2.5v5.2c0 4.7-2.8 8.3-7 10.3-4.2-2-7-5.6-7-10.3V5.5z', 'M12 3l7 2.5v5.2c0 4.7-2.8 8.3-7 10.3-4.2-2-7-5.6-7-10.3V5.5zM12 7v9.5M8.5 10.5h7'],
    head: ['!M5.5 12.5C5.5 7.8 8.2 4 12 4s6.5 3.8 6.5 8.5V18l-3 2h-7l-3-2z', 'M5.5 12.5C5.5 7.8 8.2 4 12 4s6.5 3.8 6.5 8.5V18l-3 2h-7l-3-2zM8 12h8M12 12v8M12 4V2.5'],
    body: ['!M8.5 4l3.5 2 3.5-2 4.5 3-1.7 4.2-1.8-.7V20h-9v-9.5l-1.8.7L4 7z', 'M8.5 4l3.5 2 3.5-2 4.5 3-1.7 4.2-1.8-.7V20h-9v-9.5l-1.8.7L4 7zM12 6v14M7.5 13.5h9'],
    arms: ['!M8 3.5h8l-.8 8.5c1.8 1 2.3 2.3 2.3 4v4.5h-11V16c0-1.7.5-3 2.3-4z', 'M8 3.5h8l-.8 8.5c1.8 1 2.3 2.3 2.3 4v4.5h-11V16c0-1.7.5-3 2.3-4zM8.6 9h6.8M8.8 12h6.4M10 20.5V17M13.8 20.5V17'],
    legs: ['!M7 3.5h10l-.5 9.5.5 4.5 1.5 3h-5l-1.5-9-1.5 9h-5l1.5-3L7.5 13z', 'M7 3.5h10l-.5 9.5.5 4.5 1.5 3h-5l-1.5-9-1.5 9h-5l1.5-3L7.5 13zM7.2 7h9.6'],
    ring: ['!M12 4l2.8 2.8L12 9.6 9.2 6.8z', 'M12 4l2.8 2.8L12 9.6 9.2 6.8zM9.6 9.5a6 6 0 1 0 4.8 0'],
    amulet: ['!M12 12l4 3.5-4 5-4-5z', 'M5 3.5c0 5 3 8 7 8.5 4-.5 7-3.5 7-8.5M12 12l4 3.5-4 5-4-5zM8 15.5h8'],
    potion: ['!M7 14c2.5-1.5 7 1.5 10 0 1 3.5-1 6.5-5 6.5S6 17.5 7 14z', 'M9.5 3.5h5M10.5 3.5v5C8 9.8 6.5 12 6.5 15c0 3.5 2.3 5.5 5.5 5.5s5.5-2 5.5-5.5c0-3-1.5-5.2-4-6.5v-5M7 14c2.5-1.5 7 1.5 10 0'],
    herb: ['!M11.5 20C5.5 17 5 10 9 4c4.5 4.5 5.5 10 2.5 16z', 'M11.5 20.5C5.5 17 5 10 9 4c4.5 4.5 5.5 10 2.5 16.5zM9.2 9c1 4 1.7 7.5 2.3 11.5M14.5 11c2-1.2 3.7-1.3 5.5-.8-.5 3.3-2.6 5.9-6.5 7.3'],
    bomb: ['!M10.5 9a6 6 0 1 1 0 12 6 6 0 0 1 0-12z', 'M10.5 9a6 6 0 1 1 0 12 6 6 0 0 1 0-12zM13.7 9.9l2-2.4M15.7 7.5c1-1.5 2-1.7 3-1M20.5 3.5v2M19.5 4.5h2M7.5 13.5c.5-1 1.2-1.6 2.2-1.9'],
    ore: ['!M8 5.5l6-2 5 5.5-1 7.5-7 4-6-5z', 'M8 5.5l6-2 5 5.5-1 7.5-7 4-6-5zM8 5.5l3.5 5L19 9M11.5 10.5 11 20.5M11.5 10.5 5 15.5'],
    soul: ['!M12 3c.8 3.5 5.5 5.5 5.5 11 0 3.7-2.4 6.5-5.5 6.5S6.5 17.7 6.5 14c0-2 1-3.5 2-4.5.2 1.3.8 2 1.5 2.3C10 8.5 10.5 5.5 12 3z', 'M12 3c.8 3.5 5.5 5.5 5.5 11 0 3.7-2.4 6.5-5.5 6.5S6.5 17.7 6.5 14c0-2 1-3.5 2-4.5.2 1.3.8 2 1.5 2.3C10 8.5 10.5 5.5 12 3zM12 14.5a2.2 2.2 0 0 1 2 3'],
    key: ['!M8 4.5a4 4 0 1 1 0 8 4 4 0 0 1 0-8z', 'M8 4.5a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM11 11.3l8.5 8.5M16 16.3l2-2M18.3 18.6l1.7-1.7'],
    arrow: ['!M20.5 3.5l-1 5-4-4z', 'M20.5 3.5l-1 5-4-4zM17.5 6.5 5 19M5 19l-1.5-3M5 19l3 1.5M7.5 16.5 6 13.5M7.5 16.5l3 1.5'],
    bolt: ['!M19.5 4.5l-1.5 5-3.5-3.5z', 'M19.5 4.5l-1.5 5-3.5-3.5zM16.3 7.7 6.5 17.5M4.5 16l3.5 3.5M6 19l-1.5 1'],
    spell: ['!M6 4.5h9.5c1.5 0 2.5 1 2.5 2.5v12.5H8.5C7 19.5 6 18.5 6 17z', 'M6 4.5h9.5c1.5 0 2.5 1 2.5 2.5v12.5H8.5C7 19.5 6 18.5 6 17zM6 17c0-1.5 1-2 2.5-2H18M12 7l.9 1.9 2.1.3-1.5 1.4.4 2-1.9-1-1.9 1 .4-2L9 9.2l2.1-.3z'],
    gem: ['!M8 4.5h8l4 5-8 10-8-10z', 'M8 4.5h8l4 5-8 10-8-10zM4 9.5h16M8 4.5l4 5 4-5M12 9.5v10'],
    relic: ['!M12 3l5 4.5v7L12 21l-5-6.5v-7z', 'M12 3l5 4.5v7L12 21l-5-6.5v-7zM7 7.5l5 3 5-3M12 10.5V21M7 14.5l5-4 5 4'],
    ash: ['!M12 20.5c-4 0-6.5-2-6.5-5 0-2.5 2-4 3-6.5.8 1.2 1.3 2 1.3 3C11.5 10 12 7 11 3.5c4.5 2 7.5 7 7.5 11.5 0 3.5-2.5 5.5-6.5 5.5z', 'M12 20.5c-4 0-6.5-2-6.5-5 0-2.5 2-4 3-6.5.8 1.2 1.3 2 1.3 3C11.5 10 12 7 11 3.5c4.5 2 7.5 7 7.5 11.5 0 3.5-2.5 5.5-6.5 5.5zM9 17c1.5 1 4.5 1 6 0'],
    bell: ['!M7 16c0-6 .5-9.5 5-9.5S17 10 17 16z', 'M7 16c0-6 .5-9.5 5-9.5S17 10 17 16zM5 16h14M12 6.5v-3M10.3 18.5a1.7 1.7 0 0 0 3.4 0'],
    gesture: ['!M12 4a2.3 2.3 0 1 1 0 4.6A2.3 2.3 0 0 1 12 4z', 'M12 4a2.3 2.3 0 1 1 0 4.6A2.3 2.3 0 0 1 12 4zM12 9v6M12 11 7 6.5M12 11l5-4.5M12 15l-3.5 5.5M12 15l3.5 5.5'],
    gear: ['!M12 7.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9z', 'M12 7.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9zM12 3.5v2.3M12 18.2v2.3M3.5 12h2.3M18.2 12h2.3M6 6l1.6 1.6M16.4 16.4 18 18M18 6l-1.6 1.6M7.6 16.4 6 18M12 10.8a1.2 1.2 0 1 1 0 2.4 1.2 1.2 0 0 1 0-2.4z'],
    meat: ['!M13 4.5c4-1 7 2 6 6-1 3.7-5 5.5-9 4.5-1-4 .3-9.5 3-10.5z', 'M13 4.5c4-1 7 2 6 6-1 3.7-5 5.5-9 4.5-1-4 .3-9.5 3-10.5zM10 15l-3.5 3.5M6.5 18.5c-1.5-1-3 .5-2 1.5-.5 1.5 1.5 2 2 1 1.2.2 1.5-1.7 0-2.5z'],
    car: ['!M4.5 13.5 6.5 8.500h11l2 5v5h-15z', 'M4.5 13.500 6.500 8.500h11l2 5v5h-15zM4.5 13.500h15M6.5 18.500V20M17.500 18.500V20M7.500 16h1.500M15 16h1.500'],
    chest: ['!M4 10.5h16v8.5H4z', 'M4 10.5h16v8.5H4zM4 10.5C4 7.5 5.8 5.5 8.5 5.5h7c2.7 0 4.5 2 4.5 5M10.5 10.5v3h3v-3'],
    bag: ['!M7 9.5h10c2.5 3 3 6 2 8-.8 1.7-2.5 2.5-7 2.5s-6.2-.8-7-2.5c-1-2-.5-5 2-8z', 'M7 9.5h10c2.5 3 3 6 2 8-.8 1.7-2.5 2.5-7 2.5s-6.2-.8-7-2.5c-1-2-.5-5 2-8zM8 9.5 6.5 5l3 1L12 4l2.5 2 3-1L16 9.5'],
    pistol: ['!M3.5 6.5h16v4.5h-8l-1 3H8.5L7 19.5H3.5l1.8-8.5H3.5z', 'M3.5 6.5h16v4.5h-8l-1 3H8.5L7 19.5H3.5l1.8-8.5H3.5zM19.5 7.5h1M9.5 11v3M6 8.7h10'],
    rifle: ['!M2.5 10.5h11v-2h4v2h4v2h-9l-1 3h-2l.6-3H8l-3 3.5H2.5z', 'M2.5 10.5h11v-2h4v2h4v2h-9l-1 3h-2l.6-3H8l-3 3.5H2.5zM9 8.5h3'],
    ammo: ['!M6 20.5v-9c0-3 1-5.5 2-7.5 1 2 2 4.5 2 7.5v9zM14 20.5v-9c0-3 1-5.5 2-7.5 1 2 2 4.5 2 7.5v9z', 'M6 20.5v-9c0-3 1-5.5 2-7.5 1 2 2 4.5 2 7.5v9zM14 20.5v-9c0-3 1-5.5 2-7.5 1 2 2 4.5 2 7.5v9zM6 11.5h4M14 11.5h4M6 18h4M14 18h4'],
    heart: ['!M12 20C6.5 16 3.5 12.8 3.5 9.2A4.4 4.4 0 0 1 12 7.5a4.4 4.4 0 0 1 8.5 1.7C20.5 12.8 17.5 16 12 20z', 'M12 20C6.5 16 3.5 12.8 3.5 9.2A4.4 4.4 0 0 1 12 7.5a4.4 4.4 0 0 1 8.5 1.7C20.5 12.8 17.5 16 12 20zM7 11.5h2.5L11 9l2 5 1.3-2.5H17'],
    trophy: ['!M7.5 4h9v6a4.5 4.5 0 0 1-9 0z', 'M7.5 4h9v6a4.5 4.5 0 0 1-9 0zM7.5 5.5H4.5c0 3 1 5 3.3 5.3M16.5 5.5h3c0 3-1 5-3.3 5.3M12 14.5v3M8.5 20.5h7M9.5 20.5c0-2 .8-3 2.5-3s2.5 1 2.5 3'],
    med: ['!M4.5 7.5h15v12h-15z', 'M4.5 7.5h15v12h-15zM9 7.5V5h6v2.5M12 10.5v6M9 13.5h6'],
    map: ['!M4 6.5l5-2 6 2 5-2v13l-5 2-6-2-5 2z', 'M4 6.5l5-2 6 2 5-2v13l-5 2-6-2-5 2zM9 4.5v13M15 6.5v13'],
    check: ['M4.5 12.5l5 5 10-11'],
    list: ['M8.5 6h11M8.5 12h11M8.5 18h11M4.500 6h.01M4.500 12h.01M4.500 18h.01'],
    clock: ['!M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16z', 'M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16zM12 7.5V12l3.2 2'],
    star: ['!M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9-4.3-4.1 5.9-.8z', 'M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9-4.3-4.1 5.9-.8z'],
    level: ['!M12 4l7 7.5h-3.5V20h-7v-8.5H5z', 'M12 4l7 7.5h-3.5V20h-7v-8.5H5z'],
    coin: ['!M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16z', 'M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16zM12 7a5 5 0 1 1 0 10 5 5 0 0 1 0-10zM12 9.500v5'],
    book: ['!M4 5.500c3-1 6-.5 8 1 2-1.500 5-2 8-1v13c-3-1-6-.5-8 1-2-1.500-5-2-8-1z', 'M4 5.500c3-1 6-.5 8 1 2-1.500 5-2 8-1v13c-3-1-6-.5-8 1-2-1.500-5-2-8-1zM12 6.500v13'],
    misc: ['!M12 3.5l8 4.5v8l-8 4.5L4 16V8z', 'M12 3.5l8 4.5v8l-8 4.5L4 16V8zM4 8l8 4.5L20 8M12 12.5v8'],
    // The games.
    'demons-souls': ['!M12 2.5c1 4 6 6 6 11.5a6 6 0 0 1-12 0c0-3 1.5-4.5 2.5-6 .3 1.5 1 2.3 1.7 2.6C10 7.5 10.7 5 12 2.5z', 'M12 2.5c1 4 6 6 6 11.5a6 6 0 0 1-12 0c0-3 1.5-4.5 2.5-6 .3 1.5 1 2.3 1.7 2.6C10 7.5 10.7 5 12 2.5zM9.8 15.5h.01M14.2 15.5h.01M12 17v1M3.5 21.5h17'],
    'dark-souls': ['!M12 3c1 3 4.5 4.5 4.5 8a4.5 4.5 0 0 1-9 0c0-2 1-3 2-4.2.3 1 .7 1.5 1.3 1.8C10.8 6.5 11.2 4.8 12 3z', 'M12 3c1 3 4.5 4.5 4.5 8a4.5 4.5 0 0 1-9 0c0-2 1-3 2-4.2.3 1 .7 1.5 1.3 1.8C10.8 6.5 11.2 4.8 12 3zM4.5 14.5h15c-.5 2.5-2.5 4-5 4h-5c-2.5 0-4.5-1.5-5-4zM12 18.5v3M8.5 21.5h7'],
    'elden-ring': ['!M4 8l4 4 4-6.5 4 6.5 4-4-1.5 10h-13z', 'M4 8l4 4 4-6.5 4 6.5 4-4-1.5 10h-13zM5.5 21h13M12 14.5h.01M8.5 15h.01M15.5 15h.01'],
    nightreign: ['!M14.5 3.5a8.5 8.5 0 1 0 6 12.5c-6 1.5-10-5-6-12.5z', 'M14.5 3.5a8.5 8.5 0 1 0 6 12.5c-6 1.5-10-5-6-12.5zM18.5 5v3M17 6.5h3M20.5 10.5v1.5'],
    'lies-of-p': ['!M12 7a5 5 0 1 1 0 10 5 5 0 0 1 0-10z', 'M12 7a5 5 0 1 1 0 10 5 5 0 0 1 0-10zM12 2.5V5M12 19v2.5M2.5 12H5M19 12h2.5M5.3 5.3l1.8 1.8M16.9 16.9l1.8 1.8M18.7 5.3l-1.8 1.8M7.1 16.9l-1.8 1.8M12 9.5V12l1.8 1.5'],
    // A staff over a cloud, and a blade under a wide hat.
    'black-myth-wukong': ['!M6.5 19.5a3.5 3.5 0 0 1 .3-7A5 5 0 0 1 16 11a4.3 4.3 0 0 1 1.5 8.5z', 'M6.5 19.5a3.5 3.5 0 0 1 .3-7A5 5 0 0 1 16 11a4.3 4.3 0 0 1 1.5 8.5zM3.5 6.5 20.5 3M3 4.5l1 4M20 1l1 4M9.5 16.5c.5-1.6 3-1.6 3.2 0'],
    'phantom-blade-zero': ['!M2.5 10.5 12 4l9.5 6.5z', 'M2.5 10.5 12 4l9.5 6.5zM12 4V2.5M12 13v8.5M10 13h4M10.5 13v5.5L12 21.5l1.5-3V13'],
    // A crescent over a saw, a mask with a scar, an axe with a rune, a palm over the sea.
    bloodborne: ['!M15.5 3.5a8.5 8.5 0 1 0 5 12.5A7 7 0 0 1 15.5 3.5z', 'M15.5 3.5a8.5 8.5 0 1 0 5 12.5A7 7 0 0 1 15.5 3.5zM4 21l2-1.5L8 21l2-1.5 2 1.5 2-1.5 2 1.5 2-1.5 2 1.5'],
    sekiro: ['!M5 5.5h14c0 7-2 12-7 15-5-3-7-8-7-15z', 'M5 5.5h14c0 7-2 12-7 15-5-3-7-8-7-15zM8 10l3 1.5M16 10l-3 1.5M10 16h4M14.5 3.5l3 12'],
    'god-of-war': ['!M12.5 4.5c3-1.5 6.5-1 8 1.5-1 3-1 6 .5 8.5-3 1-6 0-8-2.5z', 'M12.5 4.5c3-1.5 6.5-1 8 1.5-1 3-1 6 .5 8.5-3 1-6 0-8-2.5zM9.5 3 13 12l3.5 9M9.5 3 7.5 4M12.7 6.8l-3-1.2M13.5 11.5 10.7 12.2'],
    'gta-6': ['!M4 17.5c2.5-1.5 5.5-1.5 8 0s5.5 1.5 8 0V21H4z', 'M4 17.5c2.5-1.5 5.5-1.5 8 0s5.5 1.5 8 0M12 17c-.5-4 0-7 1-9M13 8c-2-3-5-3.500-7-1.500M13 8c-3 0-5 1.500-5.500 4M13 8c1-3.500 4-4.500 6.500-3M13 8c3-.5 5.500 1 6 4'],
    // A horned mask, two swords crossed, and a car.
    'devil-may-cry': ['!M4 3.5c.2 3.500 1.800 5.500 4.500 6.500h7C18.200 9 19.800 7 20 3.500c2 4 1.500 8-1 10.500-.5 3.500-3 6-7 7-4-1-6.500-3.500-7-7C2.500 11.500 2 7.500 4 3.500z', 'M4 3.500c.2 3.500 1.800 5.500 4.500 6.500h7c2.700-1 4.300-3 4.500-6.500 2 4 1.500 8-1 10.500-.5 3.500-3 6-7 7-4-1-6.500-3.500-7-7-2.500-2.500-3-6.500-1-10.500zM8 13.500l2.500 1.200M16 13.500l-2.500 1.200M10 18h4'],
    'witcher': ['!M4 3l1.800.3L16.500 14l-2.300 2.300L3.700 5z', 'M4 3 16.500 15.500M20 3 7.500 15.500M14 18l4-4M10 18l-4-4M17 17l3.500 3.500M7 17l-3.500 3.500'],
    // A hood over a blade, a feather, and a door shut with planks.
    'assassins-creed': ['!M12 2.5c4.5 3 7 7.5 7 13.5h-4c0-3.500-1-6-3-8-2 2-3 4.500-3 8H5C5 10 7.500 5.500 12 2.500z', 'M12 2.500c4.500 3 7 7.500 7 13.500h-4c0-3.500-1-6-3-8-2 2-3 4.500-3 8H5C5 10 7.500 5.500 12 2.500zM12 12v7.500M10.500 17l1.500 4.500 1.500-4.500'],
    wuchang: ['!M19.500 3.500c.5 7-3 13-10 14.500C8 12 12 5.500 19.500 3.500z', 'M19.500 3.500c.5 7-3 13-10 14.500C8 12 12 5.500 19.500 3.500zM17 7 4.500 20.500M12.500 11.500V8M11 13.500h4.500'],
    hogwarts: ['!M4 20.5c2-6 5-9 8-9s6 3 8 9z', 'M4 20.5h16M6.5 20.5 8 9.5l4-6 4 6 1.5 11M8 9.5h8M10.5 20.5v-4a1.5 1.5 0 0 1 3 0v4M12 12.5h.01M3 6l1 1M20 4.5l-1.5 1.5M5 3l.5.5'],
    // A wyvern's eye, a tiki mask, a demon gauntlet, a wing, a seven-pointed ball, a helm over a sword, a sphere.
    'monster-hunter': ['!M2.5 12C5.5 7 8.500 5 12 5s6.500 2 9.500 7c-3 5-6 7-9.500 7s-6.500-2-9.500-7z', 'M2.5 12C5.5 7 8.500 5 12 5s6.500 2 9.500 7c-3 5-6 7-9.500 7s-6.500-2-9.500-7zM12 6.500c2 3.500 2 7.500 0 11-2-3.500-2-7.500 0-11zM4 6l2 1.500M20 6l-2 1.500'],
    pixeljunk: ['!M7 4h10v11c0 3-2 5.500-5 5.500S7 18 7 15z', 'M7 4h10v11c0 3-2 5.500-5 5.500S7 18 7 15zM9.500 9.500h1.500M13 9.500h1.500M9.500 14.500h5v2h-5zM7 6 4 4v5l3 1M17 6l3-2v5l-3 1M10 4V2.500M14 4V2.500'],
    onimusha: ['!M8 10h8l1.500 6-2 4.500h-7l-2-4.500z', 'M8 10h8l1.500 6-2 4.500h-7l-2-4.500zM8 10 7 5.500M10.700 10V4M13.300 10V4M16 10l1-4.500M12 13.500a1.700 1.700 0 1 0 0 3.400 1.700 1.700 0 0 0 0-3.400z'],
    immortals: ['!M4 19c0-8 5-14 16-15-.5 3-1.500 5-3.500 6.500C16 13 14 15 11 15.500 9.500 18 7.500 19 4 19z', 'M4 19c0-8 5-14 16-15-.5 3-1.500 5-3.500 6.500C16 13 14 15 11 15.500 9.500 18 7.500 19 4 19zM4 19 14 9M11 12h4.500M8.500 14.500h2.500'],
    'dragon-ball': ['!M12 3.500a8.500 8.500 0 1 1 0 17 8.500 8.500 0 0 1 0-17z', 'M12 3.500a8.500 8.500 0 1 1 0 17 8.500 8.500 0 0 1 0-17zM9.500 8l.6 1.300 1.400.2-1 1 .2 1.400-1.200-.7-1.200.7.2-1.400-1-1 1.400-.2zM15 12l.6 1.300 1.400.2-1 1 .2 1.400-1.200-.7-1.200.7.2-1.400-1-1 1.400-.2z'],
    'kingdom-come': ['!M6 12c0-4.500 2.500-8 6-8s6 3.500 6 8v3H6z', 'M6 12c0-4.500 2.500-8 6-8s6 3.500 6 8v3H6zM12 4v17M8.500 11.500h7M9.500 21h5M12 4V2.500'],
    palworld: ['!M4 12a8 8 0 0 1 16 0z', 'M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16zM4 12h5M15 12h5M12 9a3 3 0 1 1 0 6 3 3 0 0 1 0-6zM12 1.500V4M18 3.500 16.500 5.500M6 3.500l1.500 2'],
    'seven-days': ['!M6 3.500h12v17H6z', 'M6 3.500h12v17H6zM3.500 8l17-2M3.500 13.500l17 1.500M3.500 19l17-2M15 11h.01'],
    // A web, a radio in the fog, a gate, a banner on a halberd.
    'spider-man': ['!M12 6l5.2 3v6L12 18l-5.2-3V9z', 'M12 2.5v19M3.800 7.200l16.400 9.600M20.200 7.200 3.800 16.800M12 9l2.600 1.500v3L12 15l-2.600-1.500v-3zM12 5.500l5.600 3.200v6.600L12 18.500l-5.600-3.200V8.700z'],
    'silent-hill': ['!M4 8.500h16v11H4z', 'M4 8.500h16v11H4zM7 8.500 17 3.500M8.500 11.500a2.500 2.500 0 1 0 0 5 2.500 2.500 0 0 0 0-5zM13.500 12h4M13.500 14h4M13.500 16h4M7 19.500V21M17 19.500V21'],
    'solo-leveling': ['!M12 3c4 2 6 5.500 6 9s-2 7-6 9c-4-2-6-5.500-6-9s2-7 6-9z', 'M12 3c4 2 6 5.500 6 9s-2 7-6 9c-4-2-6-5.500-6-9s2-7 6-9zM12 7c-1.800 1.500-2.500 3-2.500 5s.7 3.500 2.500 5c1.800-1.500 2.500-3 2.500-5S13.800 8.500 12 7zM3 8.500 1.500 7.500M3 15.500l-1.500 1M21 8.500l1.500-1M21 15.500l1.500 1'],
    'dynasty-warriors': ['!M8 5h11l-2.500 4L19 13H8z', 'M8 5h11l-2.500 4L19 13H8zM7 7v14M7 2.500l1.500 2.500L7 7.500 5.500 5zM5 21.500h4'],
    // A clock that stops at 33, a horned mask, a sun half gone, a ball, a sun with a moon, a factory.
    'crimson-desert': ['!M12 2.500 14.500 9h-5z', 'M12 2.500v13M9.500 15.500h5M12 15.500V20M10.500 21.500h3M4 12c2-3 4-4.500 6-5M20 12c-2-3-4-4.500-6-5M3.500 17c3 1.500 5.500 1.500 7 .5M20.500 17c-3 1.500-5.500 1.500-7 .5'],
    ronin: ['!M3 11.500 12 5l9 6.500z', 'M2.500 12 12 4.500 21.500 12c-6 2.300-13 2.300-19 0zM8 13.500v2.500a4 4 0 0 0 8 0v-2.500M6.500 21.500c1.500-2 3.300-3 5.500-3s4 1 5.500 3'],
    android: ['!M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16z', 'M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16zM12 8.500 15.500 14.500h-7zM12 2v2M12 20v2M2 12h2M20 12h2'],
    arena: ['!M3 16.500 12 12.500l9 4-9 4z', 'M3 16.500 12 12.500l9 4-9 4zM3 16.500V7M21 16.500V7M12 12.500V4M3 8l9-3.500L21 8M3 12l9-3.500L21 12'],
    fetch: ['!M4 15h16v5H4z', 'M12 3.500v9.500M8 9.500l4 4 4-4M4 15v5h16v-5'],
    marine: ['!M6 10a6 6 0 0 1 12 0v3H6z', 'M6 13v-3a6 6 0 0 1 12 0v3M4.500 13h15l-1.500 4.500h-12zM9 17.500 10 21h4l1-3.500M12 4v4'],
    racer: ['!M3 14 12 5l9 9-9 3z', 'M12 4.500 20.500 15 12 13 3.500 15zM12 13v6.500M8 19.500h8M5 9.500 3 8M19 9.500 21 8'],
    quest: ['!M12 3 19.500 5.500V12c0 4.500-3 7.500-7.500 9.500C7.500 19.500 4.500 16.500 4.500 12V5.500z', 'M12 3 19.500 5.500V12c0 4.500-3 7.500-7.500 9.500C7.500 19.500 4.500 16.500 4.500 12V5.500zM12 7.500v8.500M9 10h6M10.500 16h3'],
    'clair-obscur': ['!M12 3.500a8.500 8.500 0 0 1 0 17z', 'M12 3.500a8.500 8.500 0 1 1 0 17 8.500 8.500 0 0 1 0-17zM12 3.500v17M12 12l4.500-3.500M12 12l2.500 4M7.500 8.500l1 1M7.500 15.500l1-1'],
    ghost: ['!M6.500 9.500h11l-1.500 8L12 21l-4-3.500z', 'M6.500 9.500h11l-1.500 8L12 21l-4-3.500zM6.500 9.500C4.500 8 3.500 5.500 4 2.500c1 2.500 3 4 5.500 4.500M17.500 9.500c2-1.500 3-4 2.500-7-1 2.500-3 4-5.500 4.500M9 12.500l2 1M15 12.500l-2 1M10 17h4'],
    'dying-light': ['!M4.500 15a7.500 7.500 0 0 1 15 0z', 'M4.500 15a7.500 7.500 0 0 1 15 0M2 15h20M6 18.500h12M9.500 21.500h5M12 2.500v2.500M4 6.500l1.800 1.800M20 6.500l-1.800 1.800'],
    football: ['!M12 8.500l3.500 2.500-1.300 4H9.800l-1.300-4z', 'M12 3.500a8.500 8.500 0 1 1 0 17 8.500 8.500 0 0 1 0-17zM12 8.500l3.500 2.500-1.300 4H9.800l-1.300-4zM12 3.500v5M15.500 11l4.800-1.500M14.200 15l3 3.800M9.800 15l-3 3.800M8.500 11 3.700 9.500'],
    'midnight-suns': ['!M13.500 8a4.500 4.500 0 1 0 2.500 6.500A4 4 0 0 1 13.500 8z', 'M13.500 8a4.500 4.500 0 1 0 2.500 6.500A4 4 0 0 1 13.500 8zM12 1.500v3M12 19.500v3M1.500 12h3M19.500 12h3M4.600 4.600l2.100 2.100M17.300 17.300l2.100 2.100M19.400 4.600l-2.100 2.100M6.700 17.300l-2.100 2.100'],
    satisfactory: ['!M3.500 20.500V11l5 3.500V11l5 3.500V11l3-7h2.500l1.500 16.500z', 'M3.500 20.500V11l5 3.500V11l5 3.500V11l3-7h2.500l1.500 16.500zM7 17.500h2M12 17.500h2M17 17.500h1'],
    'resident-evil': ['!M12 13.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4z', 'M12 9.8a1.7 1.7 0 1 1 0 3.4 1.7 1.7 0 0 1 0-3.4zM8.7 9.5a4.2 4.2 0 1 1 6.6 0M7.6 8.6C4.6 9.3 3 12 3.7 14.8M16.4 8.6c3 .7 4.6 3.4 3.9 6.2M9 13.6a4.3 4.3 0 1 0 2.6 5.4M15 13.6a4.3 4.3 0 1 1-2.6 5.4M10 4.6C8.6 5.3 7.8 6.8 7.9 8.6M14 4.6c1.4.7 2.2 2.2 2.1 4'],
  };

  // What a word of a name says about an item.
  const HEAD = /\b(helm|helmet|hat|hood|cowl|crown|mask|cap|veil|headgear|wrappings?|circlet|coif|tricorn|kasa|visage|head|glasses|sallet|skullcap|horn|horns|blindfold)\b/i;
  const ARMS = /\b(gauntlets?|gloves?|manchettes?|bracelets?|bracers?|cuffs|handwraps|arms|fists of|hand guards?)\b/i;
  const LEGS = /\b(leggings|greaves|cuissardes|waistwraps?|trousers|boots|waistcloth|skirt|hose|shoes|pants|legwraps|loincloth|anklets?|breeches|gaiters|legs)\b/i;
  const WEAPONS: [RegExp, string][] = [
    [/grenade(?! launcher)|\bmine\b|bomb|\begg|molotov|bottle/i, 'bomb'], [/launcher|rifle|shotgun|w-?870|m1897|minigun|flamethrower|burner$|sweeper|striker|gal$|assault|machine gun|m1903|stingray|cqbr|wcx|dragoon|syg|tac$|marksman|carbine|classic 70|gm 79|rpg|atm-4|rai-den|spark shot|msbg/i, 'rifle'],
    [/handgun|punisher|red9|blacktail|matilda|sentinel|butterfly|killer7|handcannon|tmp\b|le 5|mup|jmb|sls 60|broom|mq 11|lightning hawk|magnum|44 mag|albert|samurai edge|m19\b|m1911|lemi|v61|wolfsbane|usm-ai|s\.t\.a\.k\.e|quickdraw|silencer|s&s|b934|redemption|ghost grudge|alligator|^requiem|stiri|rocket pistol/i, 'pistol'],
    [/\b(great)?shield|buckler|parma|targe|\bdoor\b/i, 'shield'],
    [/\bcrossbow|arbalest|ballista|avelyn/i, 'crossbow'],
    [/bow\b|pharis/i, 'bow'],
    [/catalyst|staff|talisman|chime|\bseal\b|pyromancy|flame\b|sceptre|scepter|sunset staff|canvas/i, 'catalyst'],
    [/halberd|glaive|scythe|partizan|lucerne|naginata|guandao|poleaxe|crescent moon/i, 'polearm'],
    [/spear|lance|pike|trident|rogue|harpoon|partisan|winged/i, 'spear'],
    [/rapier|estoc|needle|epee|stiletto/i, 'thrust'],
    [/dagger|knife|kukri|dirk|sai\b|parrying|misericorde|corvian|cinquedea|reduvia|tanto/i, 'dagger'],
    [/katana|uchigatana|scimitar|falchion|shotel|sabre|saber|curved|iaito|washing pole|nagakiba|moonveil|warblade|chikage|mandible/i, 'curved'],
    [/axe|cleaver|tomahawk|pickaxe/i, 'axe'],
    [/hammer|club|mace|maul|morning ?star|flail|whip|pick\b|smough|wrench|pipe/i, 'hammer'],
    [/claw|fist|caestus|cestus|knuckle|manikin|hookclaws/i, 'fist'],
  ];
  const BY_CATEGORY: [RegExp, string][] = [
    // GTA V.
    [/^melee$/i, 'dagger'], [/^pistols$/i, 'pistol'], [/^(smgs & mgs|rifles|shotguns|sniper rifles|heavy)$/i, 'rifle'], [/^thrown$/i, 'bomb'], [/^other$/i, 'bag'],
    // GTA VI, God of War and Sekiro.
    [/^weapon finishes$/i, 'star'], [/^weapon camos$/i, 'gem'], [/^(tops|underwear|other clothes)$/i, 'body'], [/^bottoms$|^shoes$|^waist armour$/i, 'legs'], [/^hats and masks$|^glasses$|^hairstyles$/i, 'head'], [/^(jewellery|piercings)$/i, 'ring'], [/^bags$/i, 'bag'], [/^make-up/i, 'heart'], [/^phone$/i, 'map'],
    [/^(chest armour|valhalla armour)$/i, 'body'], [/^wrist armour$/i, 'arms'], [/pommels$/i, 'sword'], [/^(runes|enchantments)$/i, 'gem'], [/^runic attacks$|^valhalla$/i, 'spell'], [/^atreus$/i, 'bow'], [/^(skills|combat arts|ninjutsu)$/i, 'star'], [/^(resources|stats)$/i, 'ore'], [/^hero upgrades$/i, 'heart'], [/^experience$/i, 'level'], [/^artifacts$|^lore$/i, 'spell'], [/^prosthetic/i, 'arms'], [/^memories$/i, 'soul'],
    [/^blood gems$/i, 'gem'], [/^caryll runes$/i, 'relic'], [/^chalices$/i, 'soul'], [/^gestures/i, 'gesture'],
    // Assassin's Creed, Wuchang and 7 Days to Die.
    [/^(outfits|outfits and looks|clothing and armour|gear)$/i, 'body'], [/^hats$/i, 'head'], [/^(tools|goods)$/i, 'hammer'], [/^books$/i, 'spell'], [/^medicine$/i, 'med'], [/^blocks$/i, 'misc'], [/^quests$/i, 'map'], [/^vehicle parts$/i, 'car'], [/^(longswords|one-handed swords|dual blades)$/i, 'sword'], [/^axes$/i, 'axe'], [/^spears$/i, 'spear'], [/^pendants$/i, 'amulet'], [/needles$/i, 'thrust'], [/ship/i, 'chest'], [/^(resources)$/i, 'ore'],
    // Hogwarts Legacy.
    [/^(combat plants|ingredients)$/i, 'herb'], [/^beast materials$/i, 'meat'], [/^brooms$/i, 'gesture'],
    // Kingdom Come, Palworld, Monster Hunter, Dragon Ball and Onimusha.
    [/^herbs and materials$/i, 'herb'], [/^dice and tools$/i, 'misc'], [/^keys and documents$/i, 'spell'], [/^accessories, gliders and shields$/i, 'amulet'], [/^spheres, medicine/i, 'potion'], [/^schematics$/i, 'map'],
    [/^(great swords|sword and shields|dual blades)$/i, 'sword'], [/^long swords$/i, 'curved'], [/^(hammers|hunting horns)$/i, 'hammer'], [/^(lances|gunlances)$/i, 'spear'], [/^(switch axes|charge blades)$/i, 'axe'], [/^insect glaives$/i, 'polearm'], [/bowguns$/i, 'crossbow'],
    [/^head armor$/i, 'head'], [/^chest armor$/i, 'body'], [/^arm armor$/i, 'arms'], [/^(waist|leg) armor$/i, 'legs'], [/^(super souls|skills: )/i, 'star'], [/^(capsules|mix items)$/i, 'potion'], [/^important items$/i, 'key'],
    [/^techniques$/i, 'star'], [/^gifts$/i, 'gem'], [/^films$/i, 'spell'], [/^healing$/i, 'potion'],
    // Silent Hill, Forza and Solo Leveling.
    [/^supplies$/i, 'med'], [/^notes and letters$/i, 'book'], [/^strange photos$/i, 'map'], [/^endings$/i, 'trophy'], [/^keys and puzzles$/i, 'key'], [/^weapons and tools$/i, 'hammer'], [/^(free cars|garage)$/i, 'car'], [/^emotes$/i, 'gesture'], [/^profile$/i, 'amulet'], [/^titles$/i, 'star'],
    // Expedition 33, Ghost, Dying Light, Captain Tsubasa, Midnight Suns and Satisfactory.
    [/^(pictos|luminas)/i, 'gem'], [/^weapons(: | not in)/i, 'sword'], [/^tints$/i, 'potion'], [/^skills to unlock$/i, 'star'], [/^journals$/i, 'book'], [/^music records$/i, 'bell'], [/^(firearms|firearms and bows|bows and firearms)$/i, 'rifle'], [/^bows and crossbows$/i, 'bow'], [/^throwables/i, 'bomb'], [/^(medicine and potions|potions and medkits|tools, medicine and boosters)$/i, 'med'], [/^weapon mods and charms$|^weapon upgrades$/i, 'gem'], [/^paragliders and gear$|^gear and special$/i, 'bag'], [/^valuables$|^currencies and blueprints$|^tokens$/i, 'coin'], [/^buggy parts$/i, 'car'], [/^easter eggs/i, 'star'],
    [/^celebrations$/i, 'gesture'], [/^boots$/i, 'legs'], [/^moves$/i, 'level'], [/^special moves$/i, 'star'], [/^kits and backgrounds$/i, 'body'], [/^music$/i, 'bell'], [/^reagents$|^food and creatures$/i, 'herb'], [/^weapons of the heroes$/i, 'sword'], [/^colors$/i, 'heart'], [/^photo booth$/i, 'map'], [/^ores and raw materials$/i, 'ore'], [/^project parts$/i, 'relic'], [/^power slugs/i, 'soul'], [/^radioactive$/i, 'ash'], [/^ficsmas$/i, 'star'],
    // The Witcher 3.
    [/^crossbows$/i, 'crossbow'], [/^horse gear$/i, 'chest'], [/^(potions|oils|decoctions)$/i, 'potion'], [/^bombs$/i, 'bomb'], [/^repair kits$/i, 'hammer'], [/^runes and glyphs$/i, 'gem'], [/^mutagens$/i, 'soul'], [/^dyes$/i, 'star'], [/^letters/i, 'spell'], [/^trophies$/i, 'trophy'], [/^gwent/i, 'relic'],
    [/^(headgear)$/i, 'head'], [/^armour$/i, 'body'], [/^bracers$/i, 'arms'], [/^leg armour$/i, 'legs'], [/^(gourds|drinks|medicines|soaks)$/i, 'potion'], [/^curios$|^accessories$|^vessels$/i, 'amulet'], [/^spirits$/i, 'soul'], [/^(ingredients|seeds)$/i, 'herb'], [/^phantom edges$/i, 'sword'], [/^(quest items|books and records)$/i, 'map'],
    [/^ammo/i, 'ammo'], [/^healing/i, 'med'], [/^maps/i, 'map'], [/^recipes/i, 'spell'], [/^treasures/i, 'gem'], [/^charms/i, 'amulet'], [/weapon parts|attachments/i, 'gear'], [/^crafting/i, 'ore'], [/^food/i, 'meat'], [/body armor/i, 'body'], [/bonus items|special items/i, 'relic'],
    [/shield/i, 'shield'], [/arrow|bolts/i, 'arrow'], [/ring/i, 'ring'], [/talisman|amulet/i, 'amulet'], [/relic/i, 'relic'],
    [/ashes of war|coals/i, 'ash'], [/spirit|ashes|bones/i, 'bell'], [/spell|sorcer|incantation|tome|scroll|cookbook/i, 'spell'],
    [/bell bearing/i, 'bell'], [/boss soul|demon soul|^souls$|covenant/i, 'soul'], [/upgrade|stone|glovewort|inorganic|material/i, 'ore'],
    [/gem|crystal tear/i, 'gem'], [/plant/i, 'herb'], [/animal|meat/i, 'meat'], [/throwable|pot/i, 'bomb'], [/perfume|grease|consumable|goods|items/i, 'potion'],
    [/gesture/i, 'gesture'], [/legion|handle/i, 'fist'], [/blade/i, 'sword'], [/part/i, 'gear'], [/costume/i, 'body'],
  ];

  // Function = Icon Of
  // The drawing of an item.
  function iconOf(item) {
    if (item.icon && SHAPES[item.icon]) return item.icon;
    const [category, name] = [String(item.category || ''), String(item.name || '')];
    if (/^(armor|costumes|attire)$/i.test(category)) return HEAD.test(name) ? 'head' : ARMS.test(name) ? 'arms' : LEGS.test(name) ? 'legs' : 'body';
    if (item.kind && /^weapons$/i.test(category)) return { melee: 'dagger', thrown: 'bomb', launcher: 'bomb', pistol: 'pistol', revolver: 'pistol' }[item.kind] || 'rifle';
    if (/^(weapons|bows|catalysts|(right|left) hand weapons)$/i.test(category)) return WEAPONS.find(([word]) => word.test(name))?.[1] || 'sword';
    if (/\bkey\b/i.test(category)) return 'key';
    if (/consumable|goods|items|throwable/i.test(category)) {
      if (/bomb|grenade|urn|knife|kukri|throw/i.test(name)) return 'bomb';
      if (/soul|rune|ergo/i.test(name)) return 'soul';
      if (/grass|moss|herb|leaf|branch|petal|flower|lotus/i.test(name)) return 'herb';
      if (/shard|stone|ore|titanite/i.test(name)) return 'ore';
    }
    return BY_CATEGORY.find(([word]) => word.test(category))?.[1] || 'misc';
  }

  // Function = Icon
  function icon(document, name, className = 'se-icon') {
    const svg = document.createElementNS(SVG, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('class', className);
    svg.setAttribute('aria-hidden', 'true');
    for (const shape of SHAPES[name] || SHAPES.misc) {
      const path = document.createElementNS(SVG, 'path');
      const light = shape.startsWith('!');
      path.setAttribute('d', light ? shape.slice(1) : shape);
      path.setAttribute('class', light ? 'se-icon-fill' : 'se-icon-line');
      svg.append(path);
    }
    return svg;
  }

  // The colour of a kind of item, in degrees.
  const HUES: Record<string, number> = { sword: 212, dagger: 200, thrust: 206, curved: 218, axe: 18, hammer: 28, fist: 12, polearm: 188, spear: 194, bow: 96, crossbow: 104,
    arrow: 100, bolt: 108, catalyst: 268, spell: 262, shield: 226, head: 36, body: 34, arms: 38, legs: 32, ring: 48, amulet: 46, potion: 350, herb: 130, bomb: 14,
    ore: 174, soul: 178, key: 52, coin: 44, book: 28, gem: 300, relic: 286, ash: 10, bell: 58, pistol: 212, rifle: 204, ammo: 44, heart: 352, trophy: 46, med: 140, map: 32, check: 140, clock: 200, star: 46, level: 130, gesture: 158, gear: 40, meat: 6, misc: 215 };

  function hueOf(name) { return HUES[name] ?? HUES.misc; }

  // Function = Hue Of Item
  // A relic of Nightreign has a colour of its own, also written in its name.
  const COLORS = { red: 4, blue: 214, yellow: 48, green: 130 };
  function hueOfItem(item) {
    const color = item.color || String(item.name || '').match(/\((Red|Blue|Yellow|Green)\)/)?.[1];
    return COLORS[String(color).toLowerCase()] ?? hueOf(iconOf(item));
  }

  // Function = Theme Of
  // The drawing and the colour of a game.
  const THEMES: Record<string, [string, string]> = {
    'demons-souls': ['demons-souls', '#8fa9dc'], 'dark-souls': ['dark-souls', '#e08a3c'], 'dark-souls-1': ['dark-souls', '#e08a3c'], 'dark-souls-2': ['dark-souls', '#5fb0a8'],
    'dark-souls-3': ['dark-souls', '#d9604a'], 'elden-ring': ['elden-ring', '#dcb65c'], nightreign: ['nightreign', '#7f95f0'], 'lies-of-p': ['lies-of-p', '#4fb3c4'],
    'black-myth-wukong': ['black-myth-wukong', '#d8a13c'], 'phantom-blade-zero': ['phantom-blade-zero', '#8fa3b5'],
    bloodborne: ['bloodborne', '#c4a46a'], sekiro: ['sekiro', '#d2683c'], 'god-of-war-2018': ['god-of-war', '#c8413a'], 'god-of-war-ragnarok': ['god-of-war', '#5a9fd8'], 'god-of-war-3': ['god-of-war', '#d99a3a'], 'gta-6': ['gta-6', '#e86fb0'], 'gta-3': ['car', '#8fa7b8'], 'gta-vice-city': ['car', '#e58ac0'], 'gta-san-andreas': ['car', '#c9a24a'],
    'nfs-hot-pursuit': ['car', '#d8574a'], 'nfs-rivals': ['car', '#4aa3d8'], 'nfs-payback': ['car', '#d99a3a'], 'nfs-heat': ['car', '#c55ad0'], 'nfs-unbound': ['car', '#8ecb3c'], 'gta-5': ['car', '#5fae62'],
    'witcher-3': ['witcher', '#5fa9b0'], 'devil-may-cry-1': ['devil-may-cry', '#d0393a'], 'devil-may-cry-2': ['devil-may-cry', '#b9525f'], 'devil-may-cry-3': ['devil-may-cry', '#e0342f'], 'devil-may-cry-4': ['devil-may-cry', '#4f8fe0'], 'devil-may-cry-5': ['devil-may-cry', '#3fb3b8'], 'dmc-definitive-edition': ['devil-may-cry', '#4f9fd6'],
    'assassins-creed-2': ['assassins-creed', '#c9483f'], 'assassins-creed-brotherhood': ['assassins-creed', '#b8443c'], 'assassins-creed-revelations': ['assassins-creed', '#8a93a8'], 'assassins-creed-3': ['assassins-creed', '#5b87c4'], 'assassins-creed-liberation': ['assassins-creed', '#4f9a7a'], 'assassins-creed-4': ['assassins-creed', '#4a8f86'],
    'assassins-creed-rogue': ['assassins-creed', '#6fa6c9'], 'assassins-creed-unity': ['assassins-creed', '#5f7fc0'], 'assassins-creed-syndicate': ['assassins-creed', '#a8763f'], 'assassins-creed-origins': ['assassins-creed', '#d9a63a'], 'assassins-creed-odyssey': ['assassins-creed', '#d98a3a'], 'assassins-creed-valhalla': ['assassins-creed', '#5aa0b8'],
    'assassins-creed-mirage': ['assassins-creed', '#b99a62'], 'assassins-creed-shadows': ['assassins-creed', '#d4363a'], 'assassins-creed-black-flag-resynced': ['assassins-creed', '#3f97b0'], 'assassins-creed-chronicles-china': ['assassins-creed', '#c94a44'], 'assassins-creed-chronicles-india': ['assassins-creed', '#cf8f3c'], 'assassins-creed-chronicles-russia': ['assassins-creed', '#a84a52'],
    wuchang: ['wuchang', '#6fb0b8'], 'hogwarts-legacy': ['hogwarts', '#c9a24a'], 'seven-days-to-die': ['seven-days', '#c8412f'], 'seven-days-to-die-ps5': ['seven-days', '#d9642f'],
    'monster-hunter-rise': ['monster-hunter', '#4f7fd6'], 'pixeljunk-monsters-2': ['pixeljunk', '#6fb84a'], 'onimusha-2': ['onimusha', '#c9423a'], 'immortals-fenyx-rising': ['immortals', '#5fb0d8'],
    'dragon-ball-kakarot': ['dragon-ball', '#e8692c'], xenoverse: ['dragon-ball', '#d9542f'], 'xenoverse-2': ['dragon-ball', '#4a86d8'], 'dragon-ball-fighterz': ['dragon-ball', '#e0892f'], 'dragon-ball-the-breakers': ['dragon-ball', '#d8743a'],
    'dragon-ball-sparking-zero': ['dragon-ball', '#8a5fd0'], 'dragon-ball-gekishin-squadra': ['dragon-ball', '#d8457a'],
    'kingdom-come-deliverance': ['kingdom-come', '#d8a02c'], 'kingdom-come-deliverance-2': ['kingdom-come', '#8f9a5c'], palworld: ['palworld', '#4fa8d0'],
    'spider-man': ['spider-man', '#e0393e'], 'spider-man-miles-morales': ['spider-man', '#d8a13c'], 'spider-man-2': ['spider-man', '#4a7fd8'], 'silent-hill-2': ['silent-hill', '#a8a48e'], 'silent-hill-f': ['silent-hill', '#d0545c'],
    'clair-obscur': ['clair-obscur', '#c9a86a'], 'ghost-of-tsushima': ['ghost', '#c8473c'], 'ghost-of-yotei': ['ghost', '#d9a13c'], 'dying-light': ['dying-light', '#d98f3a'], 'dying-light-enhanced': ['dying-light', '#e0702e'], 'dying-light-2': ['dying-light', '#d6b34a'], 'dying-light-the-beast': ['dying-light', '#8fbf4a'],
    'crimson-desert': ['crimson-desert', '#d0503c'], 'wwe-2k26': ['arena', '#d8484f'], 'rise-of-the-ronin': ['ronin', '#c9a15a'], 'detroit-become-human': ['android', '#4aa8e8'], 'aliens-fireteam-elite': ['marine', '#7fb35a'], 'aliens-fireteam-elite-2': ['marine', '#5fb8a0'],
    'star-wars-galactic-racer': ['racer', '#f0b23a'], 'dragon-quest-3': ['quest', '#4f9fe8'], 'kingdom-hearts-3': ['key', '#8f7ae8'],
    'captain-tsubasa': ['football', '#4f9fe0'], 'captain-tsubasa-2': ['football', '#e8584a'], 'midnight-suns': ['midnight-suns', '#e8b23a'], satisfactory: ['satisfactory', '#f08a3a'],
    'forza-horizon-5': ['car', '#e85a9a'], 'solo-leveling-arise-overdrive': ['solo-leveling', '#7a6ff0'], 'dynasty-warriors-9-empires': ['dynasty-warriors', '#4fa86a'], 'sao-fractured-daydream': ['sword', '#4fb0e0'],
    'resident-evil-2': ['resident-evil', '#d0484a'], 'resident-evil-3': ['resident-evil', '#5c8fd6'], 'resident-evil-4': ['resident-evil', '#c9853e'],
    'resident-evil-0': ['resident-evil', '#6fa3a8'], 'resident-evil-hd': ['resident-evil', '#c9a45c'], 'resident-evil-code-veronica': ['resident-evil', '#4f86c9'], 'resident-evil-4-2005': ['resident-evil', '#a88a5c'], 'resident-evil-5': ['resident-evil', '#e0762f'], 'resident-evil-6': ['resident-evil', '#7a7fe0'],
    'resident-evil-7': ['resident-evil', '#8fae5a'], 'resident-evil-village': ['resident-evil', '#b79a6a'], 'resident-evil-requiem': ['resident-evil', '#d2563f'],
  };
  function themeOf(id) {
    const [emblem, accent] = THEMES[id] || ['misc', '#cf963e'];
    return { emblem, accent };
  }

  return { icon, iconOf, hueOf, hueOfItem, themeOf, names: Object.keys(SHAPES) };
});
