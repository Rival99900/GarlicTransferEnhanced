// GarlicTransfer Enhanced 0.7.4: the Workshop page of Resident Evil Requiem.
//
// The weapon in 3D in the middle, as on the Tune Up screen of the game, with a card
// for each place a part can go and a line to it. Each part has three levels.
//
// It changes the `workshop` of the form: { [weapon]: { [socket]: { code, level } or null } }.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorWorkshop = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const cars = root?.GarlicSaveEditorCars || require('./save_editor_cars.js');
  const guns = root?.GarlicSaveEditorGuns || require('./save_editor_guns.js');
  const { el, button } = items;
  const SVG = 'http://www.w3.org/2000/svg';
  const MARKS = ['', '', '+', '★'];
  const SIDE_ON = -0.16;
  const ENDLESS = 999_999_999;
  // Where the card of each place stands around the weapon: (column, row).
  const CARDS = { A: [1, 1], H: [3, 3], E: [3, 1], I: [1, 2], C: [3, 2], K: [3, 3], B: [1, 3], G: [2, 4], N: [1, 4] };

  const same = (one, other) => (one?.code || '') === (other?.code || '') && (one?.level || 0) === (other?.level || 0);
  const nameOf = (socket, part) => socket.parts.find(one => one.code === part.code)?.name || part.code;

  // Function = Part Of
  // What is in a place, with the changes of the player.
  function partOf(weapon, socket, form) {
    const wanted = form.workshop?.[weapon.ref];
    return wanted && socket.id in wanted ? wanted[socket.id] : socket.now;
  }

  // Function = Collect Workshop
  function collectWorkshop(character, form) {
    const changes: any = {};
    for (const weapon of character.workshop || []) {
      for (const socket of weapon.sockets) {
        const part = partOf(weapon, socket, form);
        if (!same(part, socket.now)) (changes[weapon.ref] ||= {})[socket.id] = part || null;
      }
    }
    return changes;
  }

  // Function = List Workshop
  function listWorkshop(character, form) {
    return (character.workshop || []).flatMap(weapon => weapon.sockets.filter(socket => !same(partOf(weapon, socket, form), socket.now)).map(socket => {
      const part = partOf(weapon, socket, form);
      return { text: `${weapon.name}: ${part ? `${nameOf(socket, part)} ${MARKS[part.level]}`.trim() : `no ${socket.name.toLowerCase()}`}`, icon: 'pistol', undo: now => { delete now.workshop[weapon.ref][socket.id]; } };
    }));
  }

  // Function = Look Of
  function lookOf(weapon, form, chosen = '') {
    const on = Object.fromEntries(weapon.sockets.map(socket => { const part = partOf(weapon, socket, form); return [socket.place, part && { code: part.code, chosen: chosen === socket.id }]; }));
    return { name: weapon.name, shape: guns.shapeOf(weapon.code, on), colour: '#8a8f98', paint: [0.4, 0.4, 0, 0] };
  }

  // Function = Workshop View
  function workshopView(document, ctx) {
    const weapons = ctx.character.workshop;
    const view = ctx.view.workshop ||= { weapon: (weapons.find(one => one.sockets.length) || weapons[0]).ref, socket: '' };
    const box = el(document, 'section', 'se-workshop');
    const side = el(document, 'aside', 'card se-workshop-list');
    const main = el(document, 'section', 'card se-workshop-main');
    let stage: any = null;
    const weapon = () => weapons.find(one => one.ref === view.weapon) || weapons[0];
    const put = (socket, part, name) => ctx.act(name, form => { ((form.workshop ||= {})[weapon().ref] ||= {})[socket.id] = part; });

    function drawList() {
      const kept = side.querySelector('.se-scroll')?.scrollTop || 0;
      const head = el(document, 'header', 'se-pane-head');
      head.append(icons.icon(document, 'pistol'), el(document, 'h4', '', 'Weapons'), el(document, 'span', 'se-pane-count', String(weapons.length)));
      const list = el(document, 'div', 'se-scroll se-workshop-weapons');
      let who = '';
      for (const one of [...weapons].sort((a, b) => Number(b.who === ctx.character.name) - Number(a.who === ctx.character.name))) {
        if (one.who !== who) { who = one.who; list.append(el(document, 'h5', '', who)); }
        const node = button(document, '', () => { view.weapon = one.ref; view.socket = ''; draw(); }, 'se-workshop-weapon');
        node.setAttribute('aria-pressed', String(one.ref === weapon().ref));
        const count = one.sockets.filter(socket => partOf(one, socket, ctx.form)).length;
        const text = el(document, 'span', 'se-workshop-text');
        text.append(el(document, 'strong', '', one.name), el(document, 'span', 'se-muted', one.sockets.length ? `${count} of ${one.sockets.length} parts` : 'No parts'));
        node.append(cars.picture(document, lookOf(one, ctx.form), 'se-workshop-picture'), text);
        list.append(node);
      }
      side.replaceChildren(head, list);
      list.scrollTop = kept;
    }

    // The card of a place: its part, its level, and what else fits.
    function card(socket) {
      const part = partOf(weapon(), socket, ctx.form);
      const node = el(document, 'div', `se-workshop-card${part ? '' : ' se-free'}`);
      node.dataset.socket = socket.id;
      [node.style.gridColumn, node.style.gridRow] = (CARDS[socket.place] || [2, 4]).map(String);
      node.classList.toggle('se-changed', !same(part, socket.now));
      const pick = () => { if (view.socket !== socket.id) { view.socket = socket.id; show(); } };
      node.addEventListener('pointerenter', pick);
      node.addEventListener('focusin', pick);
      const offers = [['', part ? 'Take it off' : 'Nothing'], ...socket.parts.map(one => [one.code, one.seen ? one.name : `${one.name} (not tried yet)`])];
      const choice = items.select(document, offers, part?.code || '', socket.name);
      choice.addEventListener('change', () => put(socket, choice.value ? { code: choice.value, level: Math.min(part?.level || 1, socket.levels) } : null, choice.value ? 'Fit a part' : 'Take a part off'));
      node.append(el(document, 'strong', '', socket.name), choice);
      if (part && socket.levels > 1) {
        const levels = el(document, 'div', 'se-workshop-levels');
        for (let level = 1; level <= socket.levels; level += 1) {
          const step = button(document, ['', 'I', 'II', '★'][level], () => put(socket, { code: part.code, level }, 'Upgrade a part'));
          step.title = `Level ${level}`;
          step.setAttribute('aria-pressed', String(part.level === level));
          levels.append(step);
        }
        node.append(levels);
      }
      const gives = socket.parts.find(one => one.code === (part?.code || socket.parts[0].code))?.gives;
      if (gives) node.append(el(document, 'span', 'se-muted', gives));
      return node;
    }

    // The lines from the cards to the weapon follow it while it turns.
    let place: any = null;
    function lines() {
      const board = main.querySelector('.se-workshop-board');
      const svg = board?.querySelector('.se-workshop-lines');
      if (!place || !svg) return;
      const frame = board.getBoundingClientRect();
      const canvas = stage.canvas.getBoundingClientRect();
      svg.setAttribute('viewBox', `0 0 ${frame.width} ${frame.height}`);
      svg.replaceChildren(...weapon().sockets.flatMap(socket => {
        const spot = stage.state.look.shape.spots[socket.place];
        const node = board.querySelector(`[data-socket="${socket.id}"]`);
        if (!spot || !node) return [];
        const from = node.getBoundingClientRect();
        const [x, y] = place(spot);
        const to = [canvas.left - frame.left + x * canvas.width, canvas.top - frame.top + y * canvas.height];
        const start = [Math.min(Math.max(to[0], from.left - frame.left), from.right - frame.left), Math.min(Math.max(to[1], from.top - frame.top), from.bottom - frame.top)];
        const line = document.createElementNS(SVG, 'line');
        const dot = document.createElementNS(SVG, 'circle');
        for (const [key, value] of Object.entries({ x1: start[0], y1: start[1], x2: to[0], y2: to[1] })) line.setAttribute(key, String(value));
        for (const [key, value] of Object.entries({ cx: to[0], cy: to[1], r: socket.id === view.socket ? 5 : 3 })) dot.setAttribute(key, String(value));
        for (const one of [line, dot]) one.classList.toggle('se-chosen', socket.id === view.socket);
        return [line, dot];
      }));
    }

    function show() { stage?.show(lookOf(weapon(), ctx.form, view.socket)); }

    function bottom(one) {
      const foot = el(document, 'div', 'se-workshop-foot');
      if (one.rounds !== null) {
        const label = el(document, 'label', 'se-workshop-rounds');
        const input = el(document, 'input');
        const wear = /durability/i.test(one.ammo || '');
        Object.assign(input, { type: 'number', min: 0, max: ENDLESS, value: String(ctx.form.quantities?.[one.ref] ?? one.rounds) });
        input.addEventListener('input', () => ctx.typed(`quantity:${one.ref}`, form => { form.quantities[one.ref] = input.value === '' ? '' : Number(input.value); }));
        label.append(el(document, 'span', '', wear ? 'Durability' : 'Rounds in the weapon'), input);
        foot.append(label);
        if (one.most) foot.append(button(document, wear ? 'As new' : 'Full', () => ctx.act('Fill the weapon', form => { form.quantities[one.ref] = one.most; }), 'se-small'));
      }
      if (one.sockets.some(socket => socket.levels > 1)) {
        foot.append(button(document, 'Every part at ★', () => ctx.act('Every part at its best', form => {
          const mine = (form.workshop ||= {})[one.ref] ||= {};
          for (const socket of one.sockets) {
            const part = partOf(one, socket, form) || (socket.levels > 1 && socket.parts.find(other => other.seen));
            if (part && socket.levels > 1) mine[socket.id] = { code: part.code, level: socket.levels };
          }
        }), 'se-small btn-primary'));
      }
      return foot;
    }

    function drawMain() {
      const one = weapon();
      const head = el(document, 'header', 'se-pane-head');
      head.append(icons.icon(document, 'gear'), el(document, 'h4', '', one.name), el(document, 'span', 'se-pane-count', [one.who, one.ammo].filter(Boolean).join(', ')));
      const board = el(document, 'div', 'se-workshop-board');
      const svg = document.createElementNS(SVG, 'svg');
      svg.setAttribute('class', 'se-workshop-lines');
      if (!stage) stage = cars.viewer(document, lookOf(one, ctx.form, view.socket), next => { place = next; lines(); }, SIDE_ON, 1.5);
      stage.state.spin = false;
      // A rifle already fills the picture, a pistol does not.
      const shape = lookOf(one, ctx.form).shape;
      if (view.shown !== one.ref) Object.assign(stage.state, { near: shape.size[0] > 5 ? 1.12 : 1.5, turn: SIDE_ON, tilt: 0.17 });
      view.shown = one.ref;
      board.append(stage.canvas, svg, ...one.sockets.map(card));
      const nodes: any[] = [head, board, bottom(one)];
      if (!one.sockets.length) nodes.push(el(document, 'p', 'se-muted', 'The game has no parts for this weapon.'));
      if (one.sockets.some(socket => socket.parts.some(part => !part.seen))) nodes.push(el(document, 'p', 'se-muted', '“Not tried yet”: the part is made for this weapon, but no save here has it on. Keep the backup until you have looked at it in the game.'));
      if (one.shop.length) nodes.push(el(document, 'p', 'se-muted', `Only in the shop of the game for now: ${one.shop.join(', ')}. Once bought, its level can change here.`));
      main.replaceChildren(...nodes);
      show();
      root?.requestAnimationFrame?.(() => stage.draw());
    }

    function draw() { drawList(); drawMain(); }

    box.append(side, main);
    draw();
    return Object.assign(box, { redraw: draw });
  }

  return { workshopView, collectWorkshop, listWorkshop, partOf };
});
