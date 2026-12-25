// GarlicTransfer Enhanced 0.6.2: the two pages only GTA VI has.
//
//   Garage  the cars of the save on a turntable, their parts, their plate, and
//           the ones to add
//   Look    who Lucia or Jason looks like
//
// They change the `form` of the save editor page, as the other tabs do: its
// `garage` ({ cars, remove, add }) and its `look` ({ id, name, parts }).
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorVice = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const cars = root?.GarlicSaveEditorCars || require('./save_editor_cars.js');
  const { el, button, select, matching, chips, createPicker } = items;
  const STEP = 60;

  // How a finish of the mod shop looks: metal, gloss, flakes, change of colour.
  const FINISHES: [RegExp, number[]][] = [
    [/chrome/i, [1, 1, 0, 0]], [/brushed/i, [0.85, 0.35, 0.1, 0]], [/glitter flip/i, [0.5, 1, 1, 1]], [/flip/i, [0.6, 1, 0.1, 1]], [/pearl/i, [0.45, 1, 0.15, 0.6]], [/large flake/i, [0.4, 1, 1.4, 0]],
    [/flake/i, [0.4, 1, 0.9, 0]], [/matte metallic/i, [0.55, 0.12, 0.2, 0]], [/satin metallic/i, [0.55, 0.4, 0.15, 0]], [/premium metallic/i, [0.7, 1, 0.35, 0]], [/metallic/i, [0.5, 1, 0.2, 0]],
    [/matte/i, [0, 0.04, 0, 0]], [/satin/i, [0.05, 0.35, 0, 0]],
  ];
  const COLOURS = ['#e5383b', '#ff7a1a', '#ffc233', '#3fae5a', '#14b8a6', '#2f7bff', '#7b3ff2', '#ff4fa0', '#f3f3f6', '#8d93a1', '#15171c'];
  const FLIPS = ['#19d3c5', '#ff4fa0', '#ff4fa0', '#2f7bff', '#ff7a1a', '#c13bff', '#19d3c5', '#ffc233', '#ff8fd0', '#2f7bff', '#3f5bff'];
  const GROUPS: [string, RegExp][] = [
    ['Paint and finishes', /^respray|livery|tint|colou?r/], ['Wheels', /rim|wheel|tyre|brake/], ['Engine', /^(?:engine|transmission|boost|induction|suspension|exhaust_vfx)$/], ['Plate', /^plate/], ['Lights', /light|neon|underglow/], ['Body', /./],
  ];

  // Function = Empty Garage
  function emptyGarage() { return { cars: {}, remove: {}, add: [] }; }

  // Function = Collect Garage
  // The garage of the form, as the save editor of the game reads it.
  function collectGarage(form) {
    const garage = form.garage || emptyGarage();
    const changed: any = {};
    for (const [id, change] of Object.entries<any>(garage.cars)) {
      if (garage.remove[id]) continue;
      const mods = Object.fromEntries(Object.entries(change.mods || {}));
      const kept = { ...change, mods };
      if (!Object.keys(mods).length) delete kept.mods;
      if (Object.keys(kept).some(key => key !== 'from')) changed[id] = kept;
    }
    const remove = Object.keys(garage.remove).filter(id => garage.remove[id]);
    const found: any = {};
    if (Object.keys(changed).length) found.cars = changed;
    if (remove.length) found.remove = remove;
    if (garage.add.length) found.add = garage.add.map(({ name, class: kind, colour, ...car }) => car);
    return Object.keys(found).length ? found : null;
  }

  // Function = List Garage
  // One line for each change of the garage or of the look.
  function listVice(data, form) {
    const lines: any[] = [];
    const garage = collectGarage(form);
    const named = id => data.garage?.cars.find(car => car.id === id)?.name || 'Car';
    for (const [id, change] of Object.entries<any>(garage?.cars || {})) {
      const what = [change.plate !== undefined ? `plate ${change.plate || 'as the game gives it'}` : '', change.finish ? 'paint finish' : '', change.mods ? `${Object.keys(change.mods).length} parts` : '', change.upgrades?.length ? change.upgrades.join(', ') : '', 'drive' in change ? 'drive' : '',
        change.repair ? 'repaired, refuelled and cleaned' : '', 'protect' in change ? (change.protect ? 'bulletproof' : 'no protection') : '', change.tracker ? 'no tracker' : '', change.owner ? `given to ${change.owner === 'lucia' ? 'Lucia' : 'Jason'}` : ''].filter(Boolean);
      lines.push({ text: `${named(id)}: ${what.join(', ')}`, icon: 'car', undo: now => { delete now.garage.cars[id]; } });
    }
    for (const id of garage?.remove || []) lines.push({ text: `${named(id)}: removed`, icon: 'car', undo: now => { delete now.garage.remove[id]; } });
    (form.garage?.add || []).forEach((car, index) => lines.push({ text: `Add ${car.name}${car.plate ? `, plate ${car.plate}` : ''}`, icon: 'car', undo: now => { now.garage.add.splice(index, 1); } }));
    if (form.look) lines.push({ text: `Look: ${form.look.name} (${form.look.parts.join(', ').toLowerCase()})`, icon: 'head', undo: now => { now.look = null; } });
    return lines;
  }

  // Function = Plate Problem
  // What the game takes: 3 characters on each side of the emblem, or 7 or 8 in one block.
  function plateProblem(text) {
    const plate = String(text || '').trim().toUpperCase();
    if (!plate) return 'Type at least one character on each side.';
    if (!/^[A-Z0-9 ]+$/.test(plate)) return 'Letters A to Z and digits only.';
    const sides = plate.split(/ +/);
    if (sides.length > 2) return 'One space at most, in the middle.';
    if (sides.length === 2 ? sides.some(side => side.length > 3) : plate.length > 8) return '3 characters on each side of the emblem, or 8 without a space.';
    if (sides.length === 1 && plate.length < 4) return 'Add a part after the emblem, such as “GTE 960”.';
    return '';
  }

  // The plate as the game lays it out, for the picture of the car.
  function plateText(text) {
    const plate = String(text || '').trim().toUpperCase();
    const sides = plate.split(/ +/);
    if (sides.length === 2) return `${sides[0].padEnd(3)}  ${sides[1].padStart(3)}`;
    return plate.length < 7 && plate.length > 3 ? `${plate.slice(0, -3).padEnd(3)}  ${plate.slice(-3)}` : plate.padStart(8);
  }

  // Function = Look Of Car
  // What the 3D picture shows. The save does not say the colour: it goes by the name.
  function lookOf(data, car, change: any = {}, colour?) {
    const finish = data.finishes.find(one => one.id === (change.finish || car.finish));
    const number = [...car.name].reduce((sum, letter) => sum + letter.charCodeAt(0), 0) % COLOURS.length;
    const index = colour ?? number;
    const fitted = { ...car.fitted, ...change.mods };
    return { name: car.name, class: car.class, colour: COLOURS[index], second: FLIPS[index], paint: FINISHES.find(([words]) => finish && words.test(finish.name))?.[1] || [0.15, 1, 0, 0],
      plate: plateText(change.plate ?? car.plate), spoiler: Boolean(fitted.spoiler), police: Boolean(car.police), index };
  }

  // Function = Garage View
  function garageView(document, ctx) {
    const data = ctx.data.garage;
    const view = ctx.view.garage ||= { car: data.cars.find(car => car.modEdit)?.id || data.cars[0]?.id, adding: !data.cars.length, filter: '', class: 'All', shown: STEP, colours: {}, group: 'Body' };
    const box = el(document, 'section', 'se-garage');
    const side = el(document, 'aside', 'card se-garage-list');
    const main = el(document, 'section', 'card se-garage-main');
    const garage = () => ctx.form.garage || emptyGarage();
    const change = (name, id, edit) => ctx.act(name, form => { const all = form.garage ||= emptyGarage(); edit(all.cars[id] ||= {}, all); });
    let stage: any = null;

    const total = () => data.cars.length - Object.values(garage().remove).filter(Boolean).length + garage().add.length;

    function drawList() {
      const kept = side.querySelector('.se-scroll')?.scrollTop || 0;
      const head = el(document, 'header', 'se-pane-head');
      head.append(icons.icon(document, 'car'), el(document, 'h4', '', 'Your cars'), el(document, 'span', 'se-pane-count', `${total()} / ${data.limit}`));
      const add = button(document, 'Add a car', () => { view.adding = true; draw(); }, view.adding ? 'btn-primary' : '');
      add.dataset.action = 'add-car';
      const list = el(document, 'div', 'se-scroll se-garage-cars');
      const { cars: edited, remove, add: added } = garage();
      for (const car of data.cars) {
        const node = button(document, '', () => { view.car = car.id; view.adding = false; draw(); }, 'se-garage-car');
        node.dataset.car = car.id;
        node.setAttribute('aria-pressed', String(!view.adding && view.car === car.id));
        node.classList.toggle('se-removed', Boolean(remove[car.id]));
        node.classList.toggle('se-changed', Boolean(edited[car.id] && collectGarage({ garage: { cars: { [car.id]: edited[car.id] }, remove: {}, add: [] } })));
        const text = el(document, 'span', 'se-garage-car-text');
        text.append(el(document, 'strong', '', car.name), el(document, 'span', 'se-muted', car.place));
        node.append(cars.picture(document, lookOf(data, car, edited[car.id], view.colours[car.id])), text);
        list.append(node);
      }
      added.forEach((car, index) => {
        const node = el(document, 'div', 'se-garage-car se-new');
        const text = el(document, 'span', 'se-garage-car-text');
        text.append(el(document, 'strong', '', car.name), el(document, 'span', 'se-muted', 'To add'));
        node.append(cars.picture(document, { name: car.name, class: car.class, colour: COLOURS[index % COLOURS.length], plate: plateText(car.plate), police: car.police }), text,
          Object.assign(button(document, '×', () => ctx.act('Leave out a car', form => { form.garage.add.splice(index, 1); }), 'se-close'), { title: 'Do not add it' }));
        list.append(node);
      });
      side.replaceChildren(head, add, list);
      list.scrollTop = kept;
    }

    function line(name, ...nodes) {
      const row = el(document, 'div', 'se-field');
      row.append(el(document, 'span', 'se-field-label', name), ...nodes);
      return row;
    }

    function drawCar() {
      const car = data.cars.find(one => one.id === view.car);
      if (!car) { main.replaceChildren(el(document, 'p', 'se-empty', 'No car in this save yet: add one.')); return; }
      const now = garage().cars[car.id] || {};
      const gone = Boolean(garage().remove[car.id]);
      const head = el(document, 'header', 'se-card-head');
      const title = el(document, 'div', 'se-garage-title');
      title.append(el(document, 'h4', '', car.name), el(document, 'span', 'se-muted', [car.class, car.place, car.owner ? `${car.owner === 'lucia' ? 'Lucia' : 'Jason'}'s` : '', car.police ? 'police look' : ''].filter(Boolean).join(' · ')));
      const remove = button(document, gone ? 'Keep this car' : 'Remove this car', () => ctx.act(gone ? 'Keep a car' : 'Remove a car', form => { const all = form.garage ||= emptyGarage(); if (gone) delete all.remove[car.id]; else all.remove[car.id] = true; }), gone ? '' : 'se-danger');
      remove.dataset.action = 'remove-car';
      head.append(title, remove);

      const show = el(document, 'div', 'se-garage-stage');
      const look = lookOf(data, car, now, view.colours[car.id]);
      stage = cars.works() ? cars.viewer(document, look) : null;
      if (stage) {
        show.append(stage.canvas);
        stage.show(look);
        const swatches = el(document, 'div', 'se-swatches');
        swatches.setAttribute('role', 'group');
        swatches.setAttribute('aria-label', 'Colour of the picture');
        COLOURS.forEach((colour, index) => {
          const swatch = button(document, '', () => { view.colours[car.id] = index; draw(); }, 'se-swatch');
          swatch.style.setProperty('--se-swatch', colour);
          swatch.setAttribute('aria-pressed', String(look.index === index));
          swatch.setAttribute('aria-label', `Colour ${index + 1}`);
          swatches.append(swatch);
        });
        show.append(swatches, el(document, 'span', 'se-stage-note', 'Our own 3D shapes. The colour is only for this picture: the save does not say it.'));
      } else show.append(icons.icon(document, 'car', 'se-icon se-stage-icon'));

      const body = el(document, 'div', 'se-scroll se-garage-body');
      if (gone) body.append(el(document, 'p', 'se-warning', 'This car leaves the garage when you save.'));
      else if (!car.modEdit && !car.plateEdit) body.append(el(document, 'p', 'card-hint', 'Only a car parked in one of your garages can be changed. Park it in the game first, or remove it here and add it again.'));
      if (!gone) {
        const quick = el(document, 'div', 'se-field-grid');
        if (car.plateEdit) {
          const input = el(document, 'input', 'se-plate-input');
          const note = el(document, 'span', 'se-field-note', '3 characters, the emblem, 3 characters.');
          input.type = 'text'; input.maxLength = 9; input.value = now.plate ?? car.plate.replace(/ +/, ' ').trim(); input.name = 'plate'; input.spellcheck = false;
          input.setAttribute('aria-label', 'Plate');
          input.addEventListener('input', () => {
            const text = input.value.toUpperCase();
            const problem = plateProblem(text);
            note.textContent = problem || '3 characters, the emblem, 3 characters.';
            note.classList.toggle('se-bad', Boolean(problem));
            stage?.show(lookOf(data, car, { ...now, plate: text }, view.colours[car.id]));
            ctx.typed(`plate ${car.id}`, form => {
              const kept = (form.garage ||= emptyGarage()).cars[car.id] ||= {};
              if (problem || plateText(text) === plateText(car.plate)) { delete kept.plate; delete kept.from; } else { kept.plate = text.trim(); kept.from = car.plate; }
            });
          });
          quick.append(line('Plate', input, note));
        }
        if (car.finishEdit) {
          const finishes = select(document, [...data.finishes].sort((a, b) => a.name.localeCompare(b.name)).map(one => [one.id, one.name]), now.finish || car.finish, 'Paint finish');
          if (!data.finishes.some(one => one.id === car.finish)) finishes.prepend(Object.assign(new document.defaultView.Option('As it is', ''), { selected: !now.finish }));
          finishes.name = 'finish';
          finishes.addEventListener('change', () => change('Paint finish', car.id, one => { if (!finishes.value || finishes.value === car.finish) delete one.finish; else one.finish = finishes.value; }));
          quick.append(line('Paint finish', finishes));
        }
        const drives = data.drives[car.model] || [];
        if (car.driveEdit && drives.length) {
          const drive = select(document, [['', 'Its own'], ...drives.map(one => [one.id, one.name])], now.drive ?? car.drive ?? '', 'Drive and handling');
          drive.name = 'drive';
          drive.addEventListener('change', () => change('Drive', car.id, one => { if (drive.value === (car.drive || '')) delete one.drive; else one.drive = drive.value; }));
          quick.append(line('Drive and handling', drive, el(document, 'span', 'se-field-note', 'The whole handling of another car: wheels, engine, grip and brakes.')));
        }
        const ticks = el(document, 'div', 'se-check-grid');
        const tick = (name, key, on, note = '') => {
          const label = el(document, 'label', 'se-check');
          const input = el(document, 'input');
          input.type = 'checkbox'; input.name = key; input.checked = Boolean(now[key] ?? on);
          input.addEventListener('change', () => change(name, car.id, one => { if (input.checked === on) delete one[key]; else one[key] = input.checked; }));
          label.classList.toggle('se-changed', key in now);
          label.append(input, el(document, 'span', '', name));
          if (note) label.title = note;
          ticks.append(label);
        };
        if (car.conditionEdit) tick('Repair, refuel and clean', 'repair', false);
        if (car.protectionEdit) tick('Bulletproof glass, tyres and body', 'protect', car.protected.length > 0);
        if (car.tracker) tick('Take the tracker out', 'tracker', false, 'A mod shop can refuse a car with a tracker.');
        for (const upgrade of car.upgrades) {
          const label = el(document, 'label', 'se-check');
          const input = el(document, 'input');
          input.type = 'checkbox'; input.name = `upgrade-${upgrade}`; input.checked = (now.upgrades || []).includes(upgrade);
          input.addEventListener('change', () => change('Upgrades', car.id, one => { const chosen = new Set(one.upgrades || []); if (input.checked) chosen.add(upgrade); else chosen.delete(upgrade); if (chosen.size) one.upgrades = [...chosen]; else delete one.upgrades; }));
          label.classList.toggle('se-changed', input.checked);
          label.append(input, el(document, 'span', '', upgrade[0].toUpperCase() + upgrade.slice(1)));
          ticks.append(label);
        }
        if (quick.childElementCount) body.append(quick);
        if (ticks.childElementCount) body.append(ticks);
        if (car.modEdit) body.append(partsView(car, now));
      }
      main.replaceChildren(head, show, body);
      body.scrollTop = view.scroll || 0;
      body.onscroll = () => { view.scroll = body.scrollTop; };
    }

    // The parts of the mod shop, one line for each place of the car.
    function partsView(car, now) {
      const box = el(document, 'section', 'se-parts');
      const found = new Map();
      for (const place of data.parts[car.model] || []) {
        const group = GROUPS.find(([, words]) => words.test(place.slot))[0];
        if (!found.has(group)) found.set(group, []);
        found.get(group).push(place);
      }
      if (!found.size) return box;
      const names = GROUPS.map(([name]) => name).filter(name => found.has(name)).sort((a, b) => Number(b === 'Body') - Number(a === 'Body'));
      if (!found.has(view.group)) view.group = names[0];
      box.append(chips(document, names.map(name => [name, found.get(name).length]), view.group, name => { view.group = name; draw(); }, 'Parts of the car'));
      const grid = el(document, 'div', 'se-field-grid');
      const name = id => data.names[id] || `Part ${id}`;
      for (const place of found.get(view.group)) {
        const was = car.fitted[place.slot] ?? '';
        const value = now.mods && place.slot in now.mods ? now.mods[place.slot] ?? '' : was;
        const set = id => change(place.label, car.id, one => { const mods = one.mods ||= {}; if (id === was) delete mods[place.slot]; else mods[place.slot] = id || null; if (!Object.keys(mods).length) delete one.mods; });
        const options = place.options.map(id => ({ id, name: name(id) })).sort((a, b) => a.name.localeCompare(b.name, 'en', { numeric: true }));
        if (place.none) options.unshift({ id: '', name: 'Standard' });
        if (was && !options.some(one => one.id === was)) options.unshift({ id: was, name: `${name(was)} (fitted)` });
        let field;
        if (options.length > 40) field = createPicker(document, { items: options, value, label: place.label, placeholder: 'Search a part', onPick: one => { if (one) set(one.id); } }).box;
        else {
          field = select(document, options.map(one => [one.id, one.name]), value, place.label);
          field.name = place.slot;
          field.addEventListener('change', () => set(field.value));
        }
        const row = line(place.label, field);
        row.classList.toggle('se-changed', value !== was);
        grid.append(row);
      }
      box.append(grid);
      return box;
    }

    // ── A car to add ──
    function drawAdd() {
      const head = el(document, 'header', 'se-card-head');
      const free = data.free - garage().add.length + Object.values(garage().remove).filter(Boolean).length;
      head.append(el(document, 'h4', '', 'Add a car'), el(document, 'span', 'se-muted', free > 0 ? `${free} free place${free > 1 ? 's' : ''} in your garages` : 'No free place: give yourself a garage in World and progress, or remove a car'));
      if (data.cars.length) head.append(button(document, 'Back to your cars', () => { view.adding = false; draw(); }, 'link-button'));
      const models = [
        ...data.models.filter(car => car.known || car.callable).map(car => ({ ...car, group: car.class })),
        ...data.models.flatMap(car => car.police.map(one => ({ ...car, name: one.name, variant: one.id, police: true, group: 'Police and rescue' }))),
        ...data.standouts.map(one => ({ ...one, preset: one.id, id: one.model, class: data.models.find(car => car.id === one.model)?.class || 'Coupes', group: 'Special builds' })),
      ];
      const counts = new Map();
      for (const car of models) counts.set(car.group, (counts.get(car.group) || 0) + 1);
      const tools = el(document, 'div', 'se-toolbar');
      const search = el(document, 'input', 'se-search');
      search.type = 'search'; search.value = view.filter; search.placeholder = `Search ${models.length} vehicles`;
      search.setAttribute('aria-label', search.placeholder);
      const plate = el(document, 'input', 'se-plate-input');
      plate.type = 'text'; plate.maxLength = 9; plate.placeholder = 'GTE 960'; plate.value = view.plate || ''; plate.name = 'new-plate'; plate.spellcheck = false;
      plate.title = 'The plate of the next car';
      plate.setAttribute('aria-label', 'Plate of the next car');
      plate.addEventListener('input', () => { view.plate = plate.value.toUpperCase(); plate.classList.toggle('se-bad', Boolean(view.plate && plateProblem(view.plate))); });
      tools.append(search, plate);
      const cats = el(document, 'div');
      const grid = el(document, 'div', 'se-scroll se-garage-models');
      const add = car => ctx.act(`Add ${car.name}`, form => {
        const all = form.garage ||= emptyGarage();
        const taken = new Set(all.add.map(one => one.spot).filter(Boolean));
        const spot = data.spots.find(one => !taken.has(one.id))?.id;
        const typed = view.plate && !plateProblem(view.plate) ? view.plate.trim() : '';
        // An aircraft comes in the place of a road car, called from the phone.
        all.add.push({ model: car.id, name: car.name, class: car.class, ...(typed && !car.callable ? { plate: typed } : {}), ...(car.preset ? { standout: car.preset } : {}), ...(car.preset || car.callable && !car.known ? { spot } : {}),
          ...(car.variant ? { police: true, variant: car.variant } : car.callable && !car.known ? { slotModel: 'c1e908d2' } : {}) });
      });
      function fill() {
        const found = matching(models.filter(car => view.class === 'All' || car.group === view.class), view.filter);
        cats.replaceChildren(chips(document, [['All', models.length], ...[...counts].sort((a, b) => a[0].localeCompare(b[0]))], view.class, name => { view.class = name; view.shown = STEP; fill(); }, 'Kinds of vehicles'));
        grid.replaceChildren(...found.slice(0, view.shown).map((car, index) => {
          const node = button(document, '', () => add(car), 'se-garage-model');
          node.dataset.model = car.id;
          node.disabled = free < 1;
          node.append(cars.picture(document, { ...car, police: Boolean(car.variant), colour: COLOURS[(index * 3 + car.name.length) % COLOURS.length], second: '#19d3c5', paint: car.preset ? [0.5, 1, 0.3, 0.5] : [0.2, 1, 0, 0], plate: 'GTE  960', spoiler: Boolean(car.preset) }), el(document, 'strong', '', car.name),
            el(document, 'span', 'se-muted', car.variant ? 'Police and rescue' : car.preset ? 'Special build' : car.callable && !car.known ? `${car.class}, called from the phone` : car.class));
          return node;
        }));
        if (!found.length) grid.append(el(document, 'p', 'se-empty', 'No vehicle with this name.'));
        grid.onscroll = () => { if (view.shown < found.length && grid.scrollTop + grid.clientHeight > grid.scrollHeight - 300) { const at = grid.scrollTop; view.shown += STEP; fill(); grid.scrollTop = at; } };
      }
      search.addEventListener('input', () => { view.filter = search.value; view.shown = STEP; fill(); });
      fill();
      main.replaceChildren(head, tools, cats, grid);
    }

    function draw() { drawList(); if (view.adding) drawAdd(); else drawCar(); }
    box.append(side, main);
    draw();
    return Object.assign(box, { redraw: draw });
  }

  // Function = Look View
  const KINDS = { own: 'Their own', story: 'Characters of the story', players: 'Made by players', people: 'People of the city' };
  function lookView(document, ctx) {
    const { look } = ctx.character;
    const view = ctx.view.look ||= { filter: '', kind: 'story', shown: STEP, parts: ['Face', 'Hair', 'Body and skin', 'Clothes'] };
    const box = el(document, 'section', 'card se-look');
    if (look.problem) { box.append(el(document, 'p', 'se-warning', look.problem)); return box; }
    const head = el(document, 'header', 'se-card-head');
    const tools = el(document, 'div', 'se-toolbar');
    const search = el(document, 'input', 'se-search');
    search.type = 'search'; search.value = view.filter; search.placeholder = `Search ${look.people.length} people`;
    search.setAttribute('aria-label', search.placeholder);
    tools.append(search);
    const parts = el(document, 'div', 'se-look-parts');
    const cats = el(document, 'div');
    const grid = el(document, 'div', 'se-scroll se-look-grid');
    const counts = Object.keys(KINDS).map(kind => [kind, look.people.filter(one => one.kind === kind).length]).filter(([, count]) => count);

    const choose = one => ctx.act(`Look: ${one.name}`, form => {
      const chosen = one.parts.filter(part => one.kind === 'own' || view.parts.includes(part));
      form.look = form.look?.id === one.id || (one.id === look.now && one.id === 'own') ? null : { id: one.id, name: one.name, parts: chosen.length ? chosen : one.parts };
    });

    function fill() {
      const now = ctx.form.look;
      head.replaceChildren(el(document, 'h4', '', `${ctx.character.name} looks like ${now?.name || look.nowName}`), el(document, 'span', 'se-muted', 'The face, the hair, the body and the clothes of someone else. The missions stay the same.'));
      parts.replaceChildren(el(document, 'span', 'se-muted', 'Take their'), ...['Face', 'Hair', 'Body and skin', 'Clothes'].map(part => {
        const label = el(document, 'label', 'se-check');
        const input = el(document, 'input');
        input.type = 'checkbox'; input.checked = view.parts.includes(part); input.name = part;
        input.addEventListener('change', () => {
          view.parts = input.checked ? [...view.parts, part] : view.parts.filter(other => other !== part);
          const person = now && look.people.find(one => one.id === now.id);
          if (person && person.kind !== 'own' && view.parts.some(other => person.parts.includes(other))) ctx.act('Parts of the look', form => { form.look = { id: person.id, name: person.name, parts: person.parts.filter(other => view.parts.includes(other)) }; });
        });
        label.append(input, el(document, 'span', '', part));
        return label;
      }));
      cats.replaceChildren(chips(document, counts.map(([kind, count]) => [KINDS[kind], count]), KINDS[view.kind], name => { view.kind = Object.keys(KINDS).find(kind => KINDS[kind] === name); view.shown = STEP; fill(); }, 'Who'));
      const found = matching(view.filter ? look.people : look.people.filter(one => one.kind === view.kind), view.filter);
      grid.replaceChildren(...found.slice(0, view.shown).map(one => {
        const node = button(document, '', () => choose(one), 'se-look-person');
        node.dataset.look = one.id;
        node.style.setProperty('--se-hue', String([...one.name].reduce((sum, letter) => sum * 31 + letter.charCodeAt(0), 7) % 360));
        node.setAttribute('aria-pressed', String(now ? now.id === one.id : look.now === one.id));
        const text = el(document, 'span', 'se-look-text');
        text.append(el(document, 'strong', '', one.name), el(document, 'span', 'se-muted', one.about || one.parts.join(', ').toLowerCase()));
        node.append(portrait(document, one, ctx.character.id), text);
        if (one.tested && one.kind !== 'own') node.append(el(document, 'span', 'se-tested', 'Seen working'));
        return node;
      }));
      if (!found.length) grid.append(el(document, 'p', 'se-empty', 'Nobody with this name.'));
      grid.onscroll = () => { view.scroll = grid.scrollTop; if (view.shown < found.length && grid.scrollTop + grid.clientHeight > grid.scrollHeight - 300) { view.shown += STEP; fill(); } };
      grid.scrollTop = view.scroll || 0;
    }
    search.addEventListener('input', () => { view.filter = search.value; view.shown = STEP; view.scroll = 0; fill(); });
    fill();
    box.append(head, tools, parts, cats, grid,
      el(document, 'p', 'se-tip', 'Only the ones marked “Seen working” were reported to work by players. The others come from the data of the game: try one on a copy of your save first.'));
    return Object.assign(box, { redraw: fill });
  }

  // Function = Portrait
  // A small bust, different for each name: not the person of the game.
  function portrait(document, one, who) {
    const make = (tag, attributes) => { const node = document.createElementNS('http://www.w3.org/2000/svg', tag); for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, String(value)); return node; };
    const seed = [...one.id].reduce((sum, letter) => (sum * 33 + letter.charCodeAt(0)) >>> 0, 5381);
    const pick = (list, shift) => list[(seed >>> shift) % list.length];
    const old = /old|senior/i.test(one.name);
    const skin = pick(['#f1c7a5', '#e0a77e', '#c68558', '#9c6240', '#6f4229', '#eebd98'], 3);
    const hair = old ? '#cfcfd6' : pick(['#20161a', '#4a2f22', '#7d4a2a', '#c99a55', '#2b2b35', '#a13a2a', '#e6cf96'], 7);
    const shirt = `hsl(${seed % 360} 62% 52%)`;
    const svg = make('svg', { viewBox: '0 0 64 64', class: 'se-portrait', 'aria-hidden': 'true' });
    const long = who === 'lucia' && (seed >>> 11) % 3 > 0;
    if (long) svg.append(make('path', { d: 'M15 28c0-13 7-20 17-20s17 7 17 20c0 9 2 16 4 22H11c2-6 4-13 4-22z', fill: hair }));
    svg.append(make('path', { d: 'M7 64c1-11 9-16 19-17h12c10 1 18 6 19 17z', fill: shirt }), make('path', { d: 'M26 38h12v11c-3 4-9 4-12 0z', fill: skin }), make('path', { d: 'M26 43c3 3 9 3 12 0v3c-3 3-9 3-12 0z', fill: '#0003' }),
      make('ellipse', { cx: 32, cy: 28, rx: 11.5, ry: 14, fill: skin }));
    svg.append(make('path', { d: pick(['M20 26c-1-11 5-16 12-16s13 5 12 16c-2-6-6-9-12-9s-10 3-12 9z', 'M20 27c-2-12 5-18 13-17 8 0 13 6 11 17-1-4-3-7-6-8-6 2-12 1-15-1-2 2-3 5-3 9z', 'M20 24c0-9 5-14 12-14s12 5 12 14c-3-4-7-5-12-5s-9 1-12 5z'], 15), fill: hair }));
    if (who === 'jason' && (seed >>> 18) % 3 === 0) svg.append(make('path', { d: 'M21 31c1 9 5 13 11 13s10-4 11-13c-2 4-5 5-11 5s-9-1-11-5z', fill: hair, opacity: 0.85 }));
    if ((seed >>> 20) % 4 === 0) svg.append(make('path', { d: 'M21 25h9v5h-8zM34 25h9l-1 5h-8zM30 26h4v1.500h-4z', fill: '#15171c' }));
    else svg.append(make('circle', { cx: 27.5, cy: 28, r: 1.5, fill: '#1c1820' }), make('circle', { cx: 36.5, cy: 28, r: 1.5, fill: '#1c1820' }));
    svg.append(make('path', { d: 'M28 35.500q4 2.500 8 0', stroke: '#0006', 'stroke-width': 1.6, fill: 'none', 'stroke-linecap': 'round' }));
    return svg;
  }

  return { garageView, lookView, collectGarage, listVice, emptyGarage, plateProblem, plateText, lookOf };
});
