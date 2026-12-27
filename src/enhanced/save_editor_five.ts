// GarlicTransfer Enhanced 0.6.5: the Garage page of GTA V.
//
// A safehouse has two places for a car, and each character has a hangar, a boat
// dock and a helipad. A place is emptied, takes another vehicle, or changes the
// paint, the lights, the plate and every part of the one it holds.
//
// It changes the `parking` of the form: { [place]: { empty, model, paint, parts... } }.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorFive = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const cars = root?.GarlicSaveEditorCars || require('./save_editor_cars.js');
  const { el, button, select, matching, chips } = items;
  const STEP = 60;
  const STOCK = 255;
  const ALLOY = 156;
  const EVERY_SIDE = 15;
  const PLATE_SIZE = 8;

  const PAINTED = ['Main', 'Secondary', 'Pearl', 'Rims', 'Interior', 'Dashboard'];
  const LEVELS = { engine: 'Engine', brakes: 'Brakes', gearbox: 'Transmission', armour: 'Armour', suspension: 'Suspension' };
  // The rims a new vehicle gets (gta5/cars.rs does the same).
  const RIMS = { Motorcycles: 6, Super: 7, Muscle: 1, SUVs: 3, 'Off-Road': 4, 'Open Wheel': 10 };
  const FINISHES = { Chrome: [1, 1, 0, 0], Metals: [0.85, 0.35, 0.1, 0], Matte: [0, 0.04, 0, 0], Worn: [0, 0.15, 0, 0], Util: [0, 0.5, 0, 0], Chameleon: [0.6, 1, 0.1, 1] };
  const LIKE_PAINT = [0.5, 1, 0.2, 0];

  const hexOf = colour => `#${(colour || [0, 0, 0]).map(part => Number(part).toString(16).padStart(2, '0')).join('')}`;
  const colourOf = hex => [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16));

  // Function = Row Of Vehicle
  // [model, name, class, kit, levels, body parts, liveries]: the last four only for a road vehicle.
  function rowOf(data, model) {
    if (!data.byModel) Object.defineProperty(data, 'byModel', { value: new Map(data.vehicles.map(row => [row[0], row])) });
    return data.byModel.get(model);
  }

  // Function = Fresh Vehicle
  // What a place holds once this vehicle is parked in it.
  function fresh(place, row) {
    const road = place.kind === 'Road';
    return { ...place, model: row[0], name: row[1], paint: road ? [0, 0, 0, ALLOY, 0, 0] : [0, 0, 0, ALLOY],
      ...(road ? { tint: STOCK, wheels: RIMS[row[2]] || 0, tyres: 0, smoke: [255, 255, 255], neon: [0, 0, 0], sides: 0, plate: '', style: 1, kit: row[3] !== 65535 && row[3] !== null, parts: {} } : {}) };
  }

  // Function = Place Now
  // The place with the changes of the form on it.
  function placeNow(data, place, change: any = {}) {
    if (change.empty) return { ...place, model: '', name: '' };
    const start = change.model ? fresh(place, rowOf(data, change.model)) : place;
    if (!start.model) return start;
    const { model, paint, parts, ...rest } = change;
    return { ...start, ...rest, paint: start.paint.map((value, index) => paint?.[index] ?? value), ...(start.parts ? { parts: { ...start.parts, ...parts } } : {}) };
  }

  const same = (one, other) => String(one) === String(other);

  // Function = Collect Parking
  // The changes of the form that really change something, as the save editor reads them.
  function collectParking(data, character, form) {
    const found: any = {};
    for (const place of character.parking || []) {
      const change = form.parking?.[place.id];
      if (!change) continue;
      if (change.empty) { if (place.model) found[place.id] = { empty: true }; continue; }
      const start = change.model ? fresh(place, rowOf(data, change.model)) : place;
      if (!start.model) continue;
      const kept: any = change.model ? { model: change.model } : {};
      const paint = Object.entries(change.paint || {}).filter(([index, value]) => !same(value, start.paint[index]));
      const parts = Object.entries(change.parts || {}).filter(([part, value]) => !same(value, start.parts?.[part] ?? STOCK));
      if (paint.length) kept.paint = Object.fromEntries(paint);
      if (parts.length) kept.parts = Object.fromEntries(parts);
      for (const key of ['tint', 'sides', 'wheels', 'tyres', 'smoke', 'neon', 'style', 'plate']) if (key in change && !same(change[key], start[key])) kept[key] = change[key];
      if (Object.keys(kept).length) found[place.id] = kept;
    }
    return Object.keys(found).length ? found : null;
  }

  // Function = List Parking
  // One line for each place that changes.
  function listParking(data, character, form) {
    return Object.entries<any>(collectParking(data, character, form) || {}).map(([id, change]) => {
      const place = character.parking.find(one => one.id === id);
      const count = Object.keys(change.parts || {}).length;
      const what = change.empty ? ['emptied'] : [change.model ? 'parked' : '', change.paint ? 'paint' : '', count ? `${count} part${count > 1 ? 's' : ''}` : '', change.plate !== undefined ? `plate ${change.plate || 'empty'}` : '',
        ['tint', 'sides', 'smoke', 'neon', 'style', 'wheels', 'tyres'].some(key => key in change) ? 'look' : ''].filter(Boolean);
      return { text: `${place.place}: ${change.empty ? '' : `${placeNow(data, place, change).name} `}${what.join(', ')}`, icon: 'car', undo: now => { delete now.parking[id]; } };
    });
  }

  // Function = Every Upgrade
  // The last level of each part of the mod shop, for this vehicle.
  function everyUpgrade(row) {
    const parts: any = { turbo: 1, xenon_lights: 1 };
    for (const [part, first, count] of row?.[4] || []) if (part in LEVELS && count) parts[part] = first + count - 1;
    return parts;
  }

  // Function = Plate Problem
  function plateProblem(text) {
    return /^[A-Z0-9 ]*$/.test(String(text || '').toUpperCase()) ? '' : 'Letters A to Z, digits and spaces only.';
  }

  // Function = Look Of Place
  // What the 3D picture shows: this time, the save says the real colour.
  function lookOf(data, now) {
    const paint = data.paints.find(one => one[0] === now.paint?.[0]);
    const pearl = data.paints.find(one => one[0] === now.paint?.[2]);
    const finish = FINISHES[paint?.[1]] || LIKE_PAINT;
    return { name: now.name, class: rowOf(data, now.model)?.[2], colour: `#${paint?.[3] || '808080'}`, second: `#${paint?.[4] || pearl?.[3] || paint?.[3] || '808080'}`, paint: finish, plate: String(now.plate || '').padEnd(PLATE_SIZE), spoiler: (now.parts?.spoiler ?? STOCK) !== STOCK };
  }

  // Function = Parking View
  function parkingView(document, ctx) {
    const { data, character } = ctx;
    const view = ctx.view.parking ||= { place: character.parking.find(one => one.model)?.id || character.parking[0]?.id, choosing: false, filter: '', class: 'All', shown: STEP, group: 'Paint', painted: 0, finish: 'Metallic' };
    const box = el(document, 'section', 'se-garage');
    const side = el(document, 'aside', 'card se-garage-list');
    const main = el(document, 'section', 'card se-garage-main');
    const placeOf = id => character.parking.find(one => one.id === id);
    const nowAt = place => placeNow(data, place, ctx.form.parking?.[place.id]);
    const edit = (name, id, change, how = 'act') => ctx[how](name, form => { change((form.parking ||= {})[id] ||= {}); });
    const setPart = (name, id, part, value) => edit(name, id, change => { (change.parts ||= {})[part] = value; });

    function drawList() {
      const kept = side.querySelector('.se-scroll')?.scrollTop || 0;
      const head = el(document, 'header', 'se-pane-head');
      const used = character.parking.filter(place => nowAt(place).model).length;
      head.append(icons.icon(document, 'car'), el(document, 'h4', '', 'Parking places'), el(document, 'span', 'se-pane-count', `${used} / ${character.parking.length}`));
      const all = button(document, 'Upgrade them all', () => ctx.act('Upgrade them all', form => {
        for (const place of character.parking) {
          const now = placeNow(data, place, form.parking?.[place.id]);
          if (!now.model || !now.kit) continue;
          const change = (form.parking ||= {})[place.id] ||= {};
          change.parts = { ...change.parts, ...everyUpgrade(rowOf(data, now.model)) };
        }
      }));
      all.dataset.action = 'upgrade-all';
      all.disabled = !character.parking.some(place => nowAt(place).kit);
      const list = el(document, 'div', 'se-scroll se-garage-cars');
      const changed = collectParking(data, character, ctx.form) || {};
      for (const place of character.parking) {
        const now = nowAt(place);
        const node = button(document, '', () => { view.place = place.id; view.choosing = false; view.scroll = 0; draw(); }, 'se-garage-car');
        node.dataset.place = place.id;
        node.setAttribute('aria-pressed', String(view.place === place.id));
        node.classList.toggle('se-changed', place.id in changed);
        const text = el(document, 'span', 'se-garage-car-text');
        text.append(el(document, 'strong', '', now.name || 'Empty place'), el(document, 'span', 'se-muted', place.place));
        node.append(now.model ? cars.picture(document, lookOf(data, now)) : el(document, 'span', 'se-car-picture se-car-none', 'P'), text);
        list.append(node);
      }
      side.replaceChildren(head, all, list);
      list.scrollTop = kept;
    }

    function line(name, ...nodes) {
      const row = el(document, 'div', 'se-field');
      row.append(el(document, 'span', 'se-field-label', name), ...nodes);
      return row;
    }

    // A list of choices; what the save holds stays in it when we have no name for it.
    function choice(name, options, value, was, onChange, key = name) {
      const list = options.some(one => same(one[0], value)) ? options : [[value, 'As it is'], ...options];
      const field = select(document, list, value, name);
      field.name = key;
      field.addEventListener('change', () => onChange(Number(field.value)));
      const row = line(name, field);
      row.classList.toggle('se-changed', !same(value, was));
      return row;
    }

    function tick(name, key, on, was, onChange, note = '') {
      const label = el(document, 'label', 'se-check');
      const input = el(document, 'input');
      input.type = 'checkbox'; input.name = key; input.checked = on;
      input.addEventListener('change', () => onChange(input.checked));
      label.classList.toggle('se-changed', on !== was);
      const words = el(document, 'span', '', name);
      if (note) words.append(el(document, 'small', 'se-field-note', note));
      label.append(input, words);
      return label;
    }

    // ── The groups of the mod shop ──
    function paintGroup(place, now) {
      const wrap = el(document, 'div', 'se-paint');
      const names = PAINTED.slice(0, now.paint.length);
      const which = Math.min(view.painted, names.length - 1);
      const tabs = el(document, 'div', 'se-paint-parts');
      names.forEach((name, index) => {
        const paint = data.paints.find(one => one[0] === now.paint[index]);
        const node = button(document, '', () => { view.painted = index; draw(); }, 'se-paint-part');
        node.dataset.paint = String(index);
        node.setAttribute('aria-pressed', String(index === which));
        const dot = el(document, 'span', 'se-paint-dot');
        dot.style.setProperty('--se-swatch', `#${paint?.[3] || '808080'}`);
        node.append(dot, el(document, 'strong', '', name), el(document, 'span', 'se-muted', paint ? `${paint[1]} ${paint[2]}` : 'Unknown colour'));
        tabs.append(node);
      });
      const finishes = [...new Set<string>(data.paints.map(one => one[1]))];
      const counts = finishes.map(name => [name, data.paints.filter(one => one[1] === name).length]);
      if (!finishes.includes(view.finish)) view.finish = finishes[0];
      const grid = el(document, 'div', 'se-paint-grid');
      for (const [id, finish, name, first, second] of data.paints.filter(one => one[1] === view.finish)) {
        const node = button(document, '', () => edit(`${names[which]} colour`, place.id, change => { (change.paint ||= {})[which] = id; }), 'se-paint-swatch');
        node.title = `${finish} ${name}`;
        node.setAttribute('aria-label', node.title);
        node.setAttribute('aria-pressed', String(now.paint[which] === id));
        node.style.setProperty('--se-swatch', `#${first}`);
        node.style.setProperty('--se-swatch-end', `#${second || first}`);
        grid.append(node);
      }
      wrap.append(tabs, chips(document, counts, view.finish, name => { view.finish = name; draw(); }, 'Finish'), grid);
      return wrap;
    }

    function powerGroup(place, now, row) {
      const grid = el(document, 'div', 'se-field-grid');
      const start = placeNow(data, place, { model: ctx.form.parking?.[place.id]?.model });
      const value = part => now.parts[part] ?? STOCK;
      const was = part => start.parts?.[part] ?? STOCK;
      for (const [part, first, count] of row[4]) {
        if (!(part in LEVELS) || !count) continue;
        const levels = Array.from({ length: count }, (_, index) => [first + index, index === count - 1 ? `Level ${index + 1} (best)` : `Level ${index + 1}`]);
        grid.append(choice(LEVELS[part], [[STOCK, 'Stock'], ...levels], value(part), was(part), picked => setPart(LEVELS[part], place.id, part, picked), part));
      }
      const ticks = el(document, 'div', 'se-check-grid');
      ticks.append(tick('Turbo', 'turbo', value('turbo') !== STOCK, was('turbo') !== STOCK, on => setPart('Turbo', place.id, 'turbo', on ? 1 : STOCK)));
      const wrap = el(document, 'div', 'se-parts');
      wrap.append(grid, ticks);
      return wrap;
    }

    function wheelsGroup(place, now, row) {
      const grid = el(document, 'div', 'se-field-grid');
      const start = placeNow(data, place, { model: ctx.form.parking?.[place.id]?.model });
      const kinds = data.looks.wheels.map(([name], index) => [index, name]);
      const bike = row[2] === 'Motorcycles';
      const rims = (data.looks.wheels[now.wheels]?.[1] || []).map((name, index) => [index, name]);
      const rim = now.parts.wheels ?? STOCK;
      grid.append(choice('Kind of rims', bike ? kinds.filter(([index]) => index === 6) : kinds.filter(([index]) => index !== 6), now.wheels, start.wheels, picked => edit('Kind of rims', place.id, change => { change.wheels = picked; (change.parts ||= {}).wheels = 0; }), 'wheels-kind'),
        choice('Rims', [[STOCK, 'Stock'], ...rims], rim, start.parts?.wheels ?? STOCK, picked => setPart('Rims', place.id, 'wheels', picked), 'wheels'),
        colourField('Tyre smoke', 'smoke', place, now, start, data.looks.smoke, change => { (change.parts ||= {}).tyre_smoke = 1; }));
      const ticks = el(document, 'div', 'se-check-grid');
      ticks.append(tick('Custom tyres', 'tyres', Boolean(now.tyres), Boolean(start.tyres), on => edit('Custom tyres', place.id, change => { change.tyres = on ? 1 : 0; }), 'The white design on the side of the tyre.'),
        tick('Coloured smoke', 'tyre_smoke', (now.parts.tyre_smoke ?? STOCK) !== STOCK, (start.parts?.tyre_smoke ?? STOCK) !== STOCK, on => setPart('Coloured smoke', place.id, 'tyre_smoke', on ? 1 : STOCK)));
      const wrap = el(document, 'div', 'se-parts');
      wrap.append(grid, ticks);
      return wrap;
    }

    // A colour of the mod shop, or any other one.
    function colourField(name, key, place, now, start, known, also) {
      const current = hexOf(now[key]);
      const options = [...known.map(([label, ...colour]) => [hexOf(colour), label]), ...(known.some(([, ...colour]) => hexOf(colour) === current) ? [] : [[current, 'My own colour']])];
      const set = hex => edit(name, place.id, change => { change[key] = colourOf(hex); also(change); });
      const list = select(document, options, current, name);
      const free = el(document, 'input', 'se-colour');
      list.name = key;
      list.addEventListener('change', () => set(list.value));
      free.type = 'color'; free.value = current;
      free.setAttribute('aria-label', `${name}: any colour`);
      free.addEventListener('change', () => set(free.value));
      const both = el(document, 'div', 'se-line');
      both.append(list, free);
      const row = line(name, both);
      row.classList.toggle('se-changed', !same(now[key], start[key]));
      return row;
    }

    function lightsGroup(place, now) {
      const start = placeNow(data, place, { model: ctx.form.parking?.[place.id]?.model });
      const grid = el(document, 'div', 'se-field-grid');
      const ticks = el(document, 'div', 'se-check-grid');
      grid.append(colourField('Neon colour', 'neon', place, now, start, data.looks.neon, change => { change.sides = EVERY_SIDE; }),
        choice('Windows', data.looks.tints, now.tint, start.tint, picked => edit('Windows', place.id, change => { change.tint = picked; }), 'tint'));
      ticks.append(tick('Neon kit', 'sides', now.sides > 0, start.sides > 0, on => edit('Neon kit', place.id, change => { change.sides = on ? EVERY_SIDE : 0; if (on && !now.neon.some(Boolean)) change.neon = data.looks.neon[0].slice(1); })));
      if (now.kit) ticks.append(tick('Xenon headlights', 'xenon_lights', (now.parts.xenon_lights ?? STOCK) !== STOCK, (start.parts?.xenon_lights ?? STOCK) !== STOCK, on => setPart('Xenon headlights', place.id, 'xenon_lights', on ? 1 : STOCK)));
      const wrap = el(document, 'div', 'se-parts');
      wrap.append(grid, ticks);
      return wrap;
    }

    function bodyGroup(place, now, row) {
      const start = placeNow(data, place, { model: ctx.form.parking?.[place.id]?.model });
      const grid = el(document, 'div', 'se-field-grid');
      const add = (part, label, first, names) => {
        const list = Array.isArray(names) ? names : Array.from({ length: Number(names) || 0 }, (_, index) => `Style ${index + 1}`);
        grid.append(choice(label, [[STOCK, 'Stock'], ...list.map((name, index) => [first + index, name || `Style ${index + 1}`])], now.parts[part] ?? STOCK, start.parts?.[part] ?? STOCK, picked => setPart(label, place.id, part, picked), part));
      };
      if (row[6]?.[1]?.length) add('livery_mod', 'Livery', row[6][0], row[6][1]);
      for (const [part, label, first, names] of row[5]) add(part, label, first, names);
      const horn = row[4].find(([part]) => part === 'horn');
      if (horn?.[2]) add('horn', 'Horn', horn[1], data.looks.horns.slice(0, horn[2]).map(([name]) => name));
      return grid;
    }

    function plateGroup(place, now) {
      const start = placeNow(data, place, { model: ctx.form.parking?.[place.id]?.model });
      const grid = el(document, 'div', 'se-field-grid');
      const input = el(document, 'input', 'se-plate-input');
      const note = el(document, 'span', 'se-field-note', '8 letters, digits or spaces.');
      input.type = 'text'; input.maxLength = PLATE_SIZE; input.value = now.plate; input.name = 'plate'; input.spellcheck = false;
      input.setAttribute('aria-label', 'Plate');
      if (ctx.form.parking?.[place.id]?.model) input.placeholder = 'A new one';
      input.addEventListener('input', () => {
        const text = input.value.toUpperCase();
        const problem = plateProblem(text);
        note.textContent = problem || '8 letters, digits or spaces.';
        note.classList.toggle('se-bad', Boolean(problem));
        edit(`plate ${place.id}`, place.id, change => { if (problem || text.trim() === start.plate) delete change.plate; else change.plate = text.trim(); }, 'typed');
      });
      grid.append(line('Plate', input, note), choice('Kind of plate', data.looks.plates, now.style, start.style, picked => edit('Kind of plate', place.id, change => { change.style = picked; }), 'style'));
      return grid;
    }

    // ── One place ──
    function drawPlace() {
      const place = placeOf(view.place);
      if (!place) { main.replaceChildren(el(document, 'p', 'se-empty', 'This character has no parking place in this save.')); return; }
      const now = nowAt(place);
      const row = rowOf(data, now.model);
      const change = ctx.form.parking?.[place.id];
      const head = el(document, 'header', 'se-card-head');
      const title = el(document, 'div', 'se-garage-title');
      title.append(el(document, 'h4', '', now.name || 'Empty place'), el(document, 'span', 'se-muted', [row?.[2], place.place].filter(Boolean).join(' · ')));
      head.append(title);
      if (place.canPark) {
        const park = button(document, now.model ? 'Another vehicle' : 'Park a vehicle', () => { view.choosing = true; draw(); }, now.model ? '' : 'btn-primary');
        park.dataset.action = 'choose-vehicle';
        head.append(park);
      }
      if (now.model) {
        const empty = button(document, 'Empty this place', () => ctx.act('Empty a place', form => { (form.parking ||= {})[place.id] = { empty: true }; }), 'se-danger');
        empty.dataset.action = 'empty-place';
        head.append(empty);
      }
      if (change?.empty || change?.model) head.append(button(document, 'Take the old one back', () => ctx.act('Take the old one back', form => { delete form.parking[place.id]; }), 'link-button'));
      if (!now.model) {
        main.replaceChildren(head, el(document, 'p', 'se-empty', place.canPark ? 'Nothing is parked here. Choose any vehicle of the game, the ones of the updates too.' : 'Nothing is parked here, and nobody knows where the game parks a car in this garage: park one yourself in the game, then change it here.'));
        return;
      }
      const show = el(document, 'div', 'se-garage-stage');
      const look = lookOf(data, now);
      const stage = cars.works() ? cars.viewer(document, look) : null;
      if (stage) {
        show.append(stage.canvas, el(document, 'span', 'se-stage-note', 'Our own 3D shapes, with the real paint of the save.'));
        stage.show(look);
      } else show.append(icons.icon(document, 'car', 'se-icon se-stage-icon'));
      const body = el(document, 'div', 'se-scroll se-garage-body');
      const groups: [string, () => any][] = [['Paint', () => paintGroup(place, now)]];
      if (place.kind === 'Road') {
        if (now.kit && row?.[4]) groups.push(['Performance', () => powerGroup(place, now, row)], ['Wheels', () => wheelsGroup(place, now, row)], ['Body and horn', () => bodyGroup(place, now, row)]);
        groups.push(['Lights and windows', () => lightsGroup(place, now)], ['Plate', () => plateGroup(place, now)]);
      }
      if (!groups.some(([name]) => name === view.group)) view.group = groups[0][0];
      const bar = el(document, 'div', 'se-stage-tools');
      if (now.kit && row?.[4]) {
        const best = everyUpgrade(row);
        const every = button(document, 'Every upgrade', () => edit('Every upgrade', place.id, one => { one.parts = { ...one.parts, ...best }; }), 'btn-primary');
        every.dataset.action = 'every-upgrade';
        every.disabled = Object.entries(best).every(([part, value]) => (value === 1 && part !== 'engine' ? (now.parts[part] ?? STOCK) !== STOCK : now.parts[part] === value));
        bar.append(every, button(document, 'Back to stock', () => edit('Back to stock', place.id, one => { one.parts = Object.fromEntries(Object.keys({ ...now.parts, ...one.parts }).map(part => [part, STOCK])); })));
      } else if (place.kind === 'Road') body.append(el(document, 'p', 'card-hint', 'This vehicle takes no part from the mod shop.'));
      else body.append(el(document, 'p', 'card-hint', 'The save only keeps the vehicle and its paint here.'));
      if (bar.childElementCount) show.append(bar);
      const names = groups.length > 1 ? [chips(document, groups.map(([name]) => [name, '']), view.group, name => { view.group = name; view.scroll = 0; draw(); }, 'What to change')] : [];
      body.append(groups.find(([name]) => name === view.group)[1]());
      main.replaceChildren(head, show, ...names, body);
      body.scrollTop = view.scroll || 0;
      body.onscroll = () => { view.scroll = body.scrollTop; };
    }

    // ── The vehicle to park ──
    function drawChoice() {
      const place = placeOf(view.place);
      const road = place.kind === 'Road';
      const head = el(document, 'header', 'se-card-head');
      const title = el(document, 'div', 'se-garage-title');
      title.append(el(document, 'h4', '', 'Choose a vehicle'), el(document, 'span', 'se-muted', place.place));
      head.append(title, button(document, 'Back', () => { view.choosing = false; draw(); }, 'link-button'));
      const models = data.vehicles.filter(row => !road || row.length > 3).map(row => ({ id: row[0], name: row[1], class: row[2] }));
      const counts = new Map();
      for (const model of models) counts.set(model.class, (counts.get(model.class) || 0) + 1);
      if (view.class !== 'All' && !counts.has(view.class)) view.class = 'All';
      const search = el(document, 'input', 'se-search');
      search.type = 'search'; search.value = view.filter; search.placeholder = `Search ${models.length} vehicles`;
      search.setAttribute('aria-label', search.placeholder);
      const cats = el(document, 'div');
      const grid = el(document, 'div', 'se-scroll se-garage-models');
      const park = model => {
        view.choosing = false;
        view.scroll = 0;
        ctx.act(`Park ${model.name}`, form => { (form.parking ||= {})[place.id] = model.id === place.model ? {} : { model: model.id }; });
      };
      function fill() {
        const found = matching(models.filter(model => view.class === 'All' || model.class === view.class), view.filter);
        cats.replaceChildren(chips(document, [['All', models.length], ...[...counts].sort((a, b) => a[0].localeCompare(b[0]))], view.class, name => { view.class = name; view.shown = STEP; fill(); }, 'Kinds of vehicles'));
        grid.replaceChildren(...found.slice(0, view.shown).map((model, index) => {
          const node = button(document, '', () => park(model), 'se-garage-model');
          const paint = data.paints[(index * 7 + model.name.length * 3) % 64];
          node.dataset.model = model.id;
          node.append(cars.picture(document, { ...model, colour: `#${paint[3]}`, second: `#${paint[3]}`, paint: LIKE_PAINT, plate: 'GTE 960 ' }), el(document, 'strong', '', model.name), el(document, 'span', 'se-muted', model.class));
          return node;
        }));
        if (!found.length) grid.append(el(document, 'p', 'se-empty', 'No vehicle with this name.'));
        grid.onscroll = () => { if (view.shown < found.length && grid.scrollTop + grid.clientHeight > grid.scrollHeight - 300) { const at = grid.scrollTop; view.shown += STEP; fill(); grid.scrollTop = at; } };
      }
      search.addEventListener('input', () => { view.filter = search.value; view.shown = STEP; fill(); });
      const tools = el(document, 'div', 'se-toolbar');
      tools.append(search);
      fill();
      main.replaceChildren(head, tools, ...(road ? [] : [el(document, 'p', 'card-hint', 'A hangar, a dock and a helipad take any vehicle: a car in a hangar works too.')]), cats, grid,
        el(document, 'p', 'se-tip', 'The story can take away a car made for GTA Online that your version of the game does not have. Try one first, and keep a copy of your save.'));
    }

    function draw() { drawList(); if (view.choosing) drawChoice(); else drawPlace(); }
    box.append(side, main);
    draw();
    return Object.assign(box, { redraw: draw });
  }

  return { parkingView, collectParking, listParking, placeNow, everyUpgrade, plateProblem };
});
