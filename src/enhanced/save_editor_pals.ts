// GarlicTransfer Enhanced 0.7.2: the Pals page of Palworld.
//
// Every Pal of the player as a card: with them, in the Palbox, at the bases and in
// the two storages with a file of their own. One Pal alone opens on the right with
// all it is made of; several take the same model at once.
//
// It changes three parts of the form:
//   creatures { [Pal]: { level, nick, talents... } }, only what differs
//   copies    [{ from, to, count, name }]
//   release   { [Pal]: true }
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorPals = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const { el, button, select, matching, stepper, createPicker } = items;
  const STEP = 60;
  const ALL = 'all';
  const MODELS_KEY = 'gte-pal-models';
  // The Pals taken from a save, to put them in another one.
  const BAG_KEY = 'gte-pal-bag';
  const NAME_MOST = 24;
  const [TALENT_MOST, SOUL_MOST, STARS, WORK_MOST, COPIES_MOST] = [100, 20, 4, 9, 100];
  const HEARTS = [6000, 13000, 21000, 30000, 40000, 55000, 80000, 110000, 150000, 200000];

  // The elements, in the order of the tables: name, colour.
  const ELEMENTS = [['Neutral', '#c9b7ab'], ['Fire', '#f2643b'], ['Water', '#3f9cf0'], ['Grass', '#6cc24a'], ['Electric', '#f0c02e'], ['Ice', '#5fd0e6'], ['Ground', '#c08a4a'], ['Dark', '#b0436e'], ['Dragon', '#9a63e8']];
  const WORKS = ['Kindling', 'Watering', 'Planting', 'Electricity', 'Handiwork', 'Gathering', 'Lumbering', 'Mining', 'Oil', 'Medicine', 'Cooling', 'Transporting', 'Farming'];
  const TALENTS = ['Health', 'Attack', 'Defense'];
  const SOULS = ['Health', 'Attack', 'Defense', 'Work speed'];
  const GENDERS = [['0', 'None'], ['1', 'Male'], ['2', 'Female']];
  const SIGNS = ['', '♂', '♀'];
  const SORTS = [['save', 'Save order'], ['level', 'Highest level'], ['name', 'Name'], ['deck', 'Paldeck number'], ['talents', 'Best talents'], ['stars', 'Most stars']];
  // What a model gives, part by part.
  const PARTS: [string, string, string[]][] = [['numbers', 'Level, stars, talents, souls and trust', ['level', 'stars', 'talents', 'souls', 'trust']], ['passives', 'Passive skills', ['passives']], ['skills', 'Active skills', ['skills', 'learned']], ['work', 'Work suitability', ['work']]];

  const same = (one, other) => String(one) === String(other);

  // The rows of a list by their name in the save.
  function rowsOf(data, list) {
    const tables = data.creatures;
    if (!tables.byId) Object.defineProperty(tables, 'byId', { value: {} });
    tables.byId[list] ||= new Map(tables[list].map(row => [row[0].toLowerCase(), row]));
    return tables.byId[list];
  }
  const rowOf = (data, list, id) => rowsOf(data, list).get(String(id).toLowerCase());
  const kindOf = (data, pal) => rowOf(data, 'kinds', pal.kind);
  const elementsOf = (data, pal) => [...(kindOf(data, pal)?.[3] || '0')].map(Number);

  // Function = Pal Now
  // The Pal with the changes of the form on it.
  function palNow(data, pal, change: any = {}) {
    const now = { ...pal, ...change };
    if (change.kind) now.name = kindOf(data, now)?.[1] || pal.name;
    if (Number(now.lucky)) now.alpha = 1;
    return now;
  }

  // Function = Stats
  // Health, attack and defense as the game counts them (pals.rs does the same for the health).
  function stats(data, pal) {
    const row = kindOf(data, pal);
    if (!row) return null;
    const level = Number(pal.level);
    const [stars, awake] = [1 + Number(pal.stars) * 0.05, Number(pal.awake) ? 1.1 : 1];
    const grown = (start, each, base, talent, soul, big = 1) => Math.floor(Math.floor(start + (start === 500 ? 5 * level : 0) + base * each * level * (1 + talent * 0.003) * big) * stars * (1 + soul * 0.03) * awake);
    const big = Number(pal.alpha) || Number(pal.lucky) ? 1.2 : 1;
    return [grown(500, 0.5, row[4], pal.talents[0], pal.souls[0], big), grown(100, 0.075, row[5], pal.talents[1], pal.souls[1]), grown(50, 0.075, row[6], pal.talents[2], pal.souls[2])];
  }

  const heartsOf = trust => HEARTS.filter(points => trust >= points).length;

  // Function = Share Pals
  // The Global Palbox comes once for the save: every player sees it.
  function sharePals(data) {
    const global = data.creatures?.global;
    for (const { creatures } of global ? data.characters : []) {
      if (!creatures || creatures.boxes.some(one => one.id === global.box.id)) continue;
      creatures.boxes.push(global.box);
      creatures.list = [...creatures.list, ...global.list];
    }
    return data;
  }

  // Function = Collect Pals
  // What changed, in the format of the editor; null when nothing did.
  function collectPals(character, form) {
    const found: any = {};
    const known = new Map(character.creatures.list.map(pal => [pal.id, pal]));
    const release = Object.keys(form.release || {}).filter(id => form.release[id] && known.has(id));
    const creatures: any = {};
    for (const [id, change] of Object.entries<any>(form.creatures || {})) {
      const pal: any = known.get(id);
      if (!pal || release.includes(id)) continue;
      const kept = Object.fromEntries(Object.entries(change).filter(([key, value]) => !same(value, pal[key]) && (key !== 'heal' || value)));
      if (Object.keys(kept).length) creatures[id] = kept;
    }
    if (Object.keys(creatures).length) found.creatures = creatures;
    if (form.copies?.length) found.copies = form.copies.map(({ from, to, count }) => ({ from, to, count, ...(creatures[from] ? { changes: creatures[from] } : {}) }));
    if (release.length) found.release = release;
    return Object.keys(found).length ? found : null;
  }

  const LABELS = { nick: 'name', kind: 'species', level: 'level', gender: 'gender', alpha: 'alpha', lucky: 'lucky', awake: 'awakened', stars: 'stars', talents: 'talents', souls: 'souls', trust: 'trust', skills: 'active skills', learned: 'known skills', passives: 'passive skills', work: 'work', food: 'food', calm: 'SAN', heal: 'healed' };

  // Function = List Pals
  // One line for each Pal that changes.
  function listPals(data, character, form) {
    const changes = collectPals(character, form) || {};
    const nameOf = id => { const pal = character.creatures.list.find(one => one.id === id); return pal ? palNow(data, pal, form.creatures?.[id]).nick || palNow(data, pal, form.creatures?.[id]).name : 'Pal'; };
    return [
      ...Object.entries<any>(changes.creatures || {}).map(([id, change]) => ({ text: `${nameOf(id)}: ${Object.keys(change).map(key => key === 'level' ? `level ${change.level}` : LABELS[key]).join(', ')}`, icon: 'palworld', undo: now => { delete now.creatures[id]; } })),
      ...(form.copies || []).map((copy, index) => ({ text: `${copy.name || nameOf(copy.from)} × ${copy.count} more`, icon: 'palworld', undo: now => { now.copies.splice(index, 1); } })),
      ...(changes.release || []).map(id => ({ text: `${nameOf(id)}: released`, icon: 'palworld', undo: now => { delete now.release[id]; } })),
    ];
  }

  // Function = Perfect
  // As strong as the game allows, with the skills of a fight or of a base.
  function perfect(data, work = false) {
    return { level: data.creatures.highest, stars: STARS, talents: [TALENT_MOST, TALENT_MOST, TALENT_MOST], souls: [SOUL_MOST, SOUL_MOST, SOUL_MOST, SOUL_MOST], trust: data.creatures.trust,
      passives: work ? ['CraftSpeed_up3', 'CraftSpeed_up2', 'PAL_FullStomach_Down_3', 'PAL_Sanity_Down_3'] : ['Legend', 'PAL_ALLAttack_up3', 'PAL_ALLAttack_up2', 'Noukin'], ...(work ? { work: WORKS.map(() => WORK_MOST) } : {}) };
  }
  const builtIn = data => [
    { name: 'Perfect fighter', fixed: true, values: perfect(data) }, { name: 'Perfect worker', fixed: true, values: perfect(data, true) },
    { name: 'Fastest mount', fixed: true, values: { ...perfect(data), passives: ['Legend', 'MoveSpeed_up_3', 'MoveSpeed_up_2', 'Stamina_Up_3'].filter(id => rowOf(data, 'passives', id)) } },
    { name: `Level ${data.creatures.most} (modded)`, fixed: true, values: { ...perfect(data), level: data.creatures.most } },
  ];

  // The models of the player stay on this computer.
  function readModels() {
    try { const list = JSON.parse(root?.localStorage?.getItem(MODELS_KEY) || '[]'); return Array.isArray(list) ? list.filter(one => one?.name && one.values) : []; } catch { return []; }
  }
  function writeModels(list) { try { root?.localStorage?.setItem(MODELS_KEY, JSON.stringify(list)); } catch { /* kept for this visit only */ } }

  function readBag() {
    try { const list = JSON.parse(root?.localStorage?.getItem(BAG_KEY) || '[]'); return Array.isArray(list) ? list.filter(one => one && typeof one.raw === 'string') : []; } catch { return []; }
  }
  function writeBag(list) { try { root?.localStorage?.setItem(BAG_KEY, JSON.stringify(list)); return true; } catch { return false; } }

  // Function = Pals View
  function palsView(document, ctx) {
    const { data, character } = ctx;
    const { boxes, list: all } = character.creatures;
    const view = ctx.view.pals ||= { box: ALL, filter: '', element: '', only: '', sort: 'save', shown: STEP, selected: new Set(all[0] ? [all[0].id] : []), last: '', parts: new Set(['numbers', 'passives', 'work']), model: '0', scroll: 0, side: 0 };
    const mine = view.models ||= readModels();
    const bag = readBag();
    const page = el(document, 'section', 'se-pals');
    const main = el(document, 'section', 'card se-pals-main');
    const side = el(document, 'aside', 'card se-pals-side');
    const nowOf = pal => palNow(data, pal, ctx.form.creatures?.[pal.id]);
    const isOut = pal => Boolean(ctx.form.release?.[pal.id]);
    const chosen = () => all.filter(pal => view.selected.has(pal.id));

    // Every change goes through here: only what differs from the save stays in the form.
    const put = (name, pals, values, how = 'act') => ctx[how](name, form => {
      form.creatures ||= {};
      for (const pal of pals) {
        const next = { ...form.creatures[pal.id], ...(typeof values === 'function' ? values(palNow(data, pal, form.creatures[pal.id])) : values) };
        for (const [key, value] of Object.entries(next)) if (same(value, pal[key])) delete next[key];
        if (Object.keys(next).length) form.creatures[pal.id] = next; else delete form.creatures[pal.id];
      }
    });
    const replaced = (list, index, value) => list.map((one, at) => (at === index ? value : one));

    function dots(pal) {
      const row = el(document, 'span', 'se-pal-elements');
      for (const at of elementsOf(data, pal)) {
        const dot = el(document, 'span', 'se-pal-dot');
        dot.style.setProperty('--pal', ELEMENTS[at][1]);
        dot.title = ELEMENTS[at][0];
        row.append(dot);
      }
      return row;
    }

    // Our own drawing: the colours of its elements and the first letters of its name.
    function portrait(pal, big = false) {
      const [first, second = first] = elementsOf(data, pal).map(at => ELEMENTS[at][1]);
      const node = el(document, 'span', big ? 'se-pal-face se-pal-face-big' : 'se-pal-face', pal.name.replace(/[^\p{L}]/gu, '').slice(0, 2));
      node.style.setProperty('--pal', first);
      node.style.setProperty('--pal-end', second);
      node.setAttribute('aria-hidden', 'true');
      if (Number(pal.lucky)) node.classList.add('se-pal-lucky'); else if (Number(pal.alpha)) node.classList.add('se-pal-alpha');
      return node;
    }

    function badges(pal) {
      const row = el(document, 'span', 'se-pal-badges');
      const add = (text, className, title) => { const one = el(document, 'span', `se-pal-badge ${className}`, text); one.title = title; row.append(one); };
      if (Number(pal.lucky)) add('Lucky', 'se-pal-badge-lucky', 'Lucky Pal'); else if (Number(pal.alpha)) add('Alpha', 'se-pal-badge-alpha', 'Alpha Pal');
      if (Number(pal.awake)) add('Awakened', 'se-pal-badge-awake', 'Awakened: 10% more of everything');
      if (pal.ill && !pal.heal) add('Hurt', 'se-pal-badge-ill', 'Sick or fallen');
      return row;
    }

    function passiveChip(id) {
      const row = rowOf(data, 'passives', id);
      const rank = row?.[2] ?? 0;
      const chip = el(document, 'span', `se-pal-passive ${rank < 0 ? 'se-pal-bad' : rank >= 4 ? 'se-pal-best' : rank >= 2 ? 'se-pal-good' : ''}`, row?.[1] || id);
      if (row?.[3]) chip.title = row[3];
      return chip;
    }

    // ── The list ──
    function found() {
      const inBox = all.filter(pal => view.box === ALL || pal.box === view.box).map(pal => ({ pal, now: nowOf(pal) }));
      const named = matching(inBox.map(one => ({ ...one, name: `${one.now.name} ${one.now.nick}`, note: one.now.passives.map(id => rowOf(data, 'passives', id)?.[1] || id).join(' ') })), view.filter)
        .filter(({ now, pal }) => (!view.element || elementsOf(data, now).includes(Number(view.element)))
          && (!view.only || (view.only === 'changed' ? Boolean(collectPals(character, ctx.form)?.creatures?.[pal.id]) || isOut(pal) : view.only === 'ill' ? pal.ill : Number(now[view.only]))));
      const total = one => one.now.talents.reduce((sum, value) => sum + Number(value), 0);
      const order = { level: (a, b) => b.now.level - a.now.level, name: (a, b) => a.now.name.localeCompare(b.now.name), deck: (a, b) => (kindOf(data, a.now)?.[2] ?? 999) - (kindOf(data, b.now)?.[2] ?? 999), talents: (a, b) => total(b) - total(a), stars: (a, b) => b.now.stars - a.now.stars }[view.sort];
      return order ? named.sort(order) : named;
    }

    function choose(event, pal, list) {
      if (event.shiftKey && view.last) {
        const [from, to] = [list.findIndex(one => one.pal.id === view.last), list.findIndex(one => one.pal.id === pal.id)].sort((a, b) => a - b);
        if (from >= 0) for (const one of list.slice(from, to + 1)) view.selected.add(one.pal.id);
      } else if (event.ctrlKey || event.metaKey) {
        if (!view.selected.delete(pal.id)) view.selected.add(pal.id);
      } else view.selected = new Set([pal.id]);
      view.last = pal.id;
      view.side = 0;
      draw();
    }

    function card({ pal, now }, list) {
      const node = button(document, '', event => choose(event, pal, list), 'se-pal');
      node.dataset.pal = pal.id;
      node.setAttribute('aria-pressed', String(view.selected.has(pal.id)));
      node.classList.toggle('se-changed', Boolean(ctx.form.creatures?.[pal.id]));
      node.classList.toggle('se-removed', isOut(pal));
      const text = el(document, 'span', 'se-pal-text');
      const title = el(document, 'span', 'se-pal-title');
      title.append(el(document, 'strong', '', now.nick || now.name), dots(now));
      text.append(title, el(document, 'span', 'se-pal-line', [`Lv. ${now.level}`, SIGNS[now.gender], now.nick ? now.name : '', Number(now.stars) > STARS ? `★ ${now.stars}` : '★'.repeat(Number(now.stars))].filter(Boolean).join('  ')), badges(now));
      const bars = el(document, 'span', 'se-pal-bars');
      now.talents.forEach((value, at) => { const bar = el(document, 'span', 'se-pal-bar'); bar.style.setProperty('--full', `${value}%`); bar.title = `${TALENTS[at]} talent: ${value}`; bars.append(bar); });
      node.append(portrait(now), text, bars);
      return node;
    }

    function drawMain() {
      const kept = main.querySelector('.se-scroll')?.scrollTop ?? view.scroll;
      const list = found();
      const head = el(document, 'header', 'se-pane-head');
      head.append(icons.icon(document, 'palworld'), el(document, 'h4', '', 'Pals'), el(document, 'span', 'se-pane-count', `${list.length} of ${all.length}`));
      const every = button(document, view.selected.size > 1 ? `${view.selected.size} selected` : 'Select these', () => { view.selected = new Set(view.selected.size > 1 ? [...view.selected].slice(0, 1) : list.map(one => one.pal.id)); draw(); }, 'se-small');
      every.dataset.action = 'select-all';
      every.disabled = list.length < 2 && view.selected.size < 2;
      head.append(every);
      const shelves = el(document, 'div', 'se-pals-boxes');
      shelves.setAttribute('role', 'group');
      for (const one of [{ id: ALL, name: 'All' }, ...boxes]) {
        const count = one.id === ALL ? all.length : all.filter(pal => pal.box === one.id).length;
        const node = button(document, '', () => { view.box = one.id; view.shown = STEP; view.scroll = 0; main.querySelector('.se-scroll')?.scrollTo?.(0, 0); draw(); }, 'se-choice');
        node.dataset.box = one.id;
        node.setAttribute('aria-pressed', String(view.box === one.id));
        node.append(el(document, 'span', '', one.name), el(document, 'span', 'se-cat-count', one.slots ? `${count}/${one.slots}` : String(count)));
        shelves.append(node);
      }
      const tools = el(document, 'div', 'se-toolbar');
      const search = el(document, 'input', 'se-search');
      search.type = 'search'; search.value = view.filter; search.placeholder = 'Name or passive skill'; search.setAttribute('aria-label', search.placeholder);
      search.addEventListener('input', () => { view.filter = search.value; view.shown = STEP; const at = search.selectionStart; drawMain(); const next = main.querySelector('.se-search'); next.focus(); next.setSelectionRange?.(at, at); });
      const pick = (key, options, label) => {
        const node = select(document, options, view[key], label);
        node.addEventListener('change', () => { view[key] = node.value; view.shown = STEP; drawMain(); });
        return node;
      };
      tools.append(search, pick('element', [['', 'Every element'], ...ELEMENTS.map(([name], at) => [String(at), name])], 'Element'),
        pick('only', [['', 'Every Pal'], ['alpha', 'Alpha'], ['lucky', 'Lucky'], ['ill', 'Hurt or sick'], ['changed', 'Changed']], 'Show'), pick('sort', SORTS, 'Sort'));
      // A whole box somewhere else, in one go.
      const targets = boxes.filter(one => ['palbox', 'dimension', 'global'].includes(one.id) && one.id !== view.box).map(one => [one.id, one.name]);
      const whole = el(document, 'div', 'se-toolbar se-pals-whole');
      if (targets.length && list.length) {
        if (!targets.some(([id]) => id === view.all)) view.all = (targets.find(([id]) => id === 'dimension') || targets[0])[0];
        const to = select(document, targets, view.all, 'Where all of them go');
        to.addEventListener('change', () => { view.all = to.value; });
        const copy = button(document, list.length > 1 ? `Copy these ${list.length} Pals to` : 'Copy this Pal to', () => ctx.act('Copy a box', form => { for (const { pal } of list) (form.copies ||= []).push({ from: pal.id, to: view.all, count: 1 }); }), 'se-small');
        copy.dataset.action = 'copy-box';
        whole.append(copy, to);
      }
      const grid = el(document, 'div', 'se-scroll se-pals-grid');
      grid.append(...list.slice(0, view.shown).map(one => card(one, list)));
      if (!list.length) grid.append(el(document, 'p', 'se-empty', 'No Pal here.'));
      if (list.length > view.shown) grid.append(button(document, `Show ${Math.min(STEP * 2, list.length - view.shown)} more`, () => { view.shown += STEP * 2; drawMain(); }, 'se-more'));
      main.replaceChildren(head, shelves, tools, ...(whole.childNodes.length ? [whole] : []), grid);
      grid.scrollTop = kept;
      grid.addEventListener('scroll', () => { view.scroll = grid.scrollTop; });
    }

    // ── One Pal ──
    function section(title, ...nodes) {
      const box = el(document, 'section', 'se-pal-section');
      box.append(el(document, 'h5', '', title), ...nodes);
      return box;
    }

    // A number with its bar: the bar is dragged, the number is typed.
    function slider(label, value, most, was, onChange, key) {
      const row = el(document, 'div', 'se-pal-slider');
      const range = el(document, 'input');
      const input = items.numberInput(document, { value, max: most, label });
      const show = next => { range.style.setProperty('--full', `${(next / most) * 100}%`); row.classList.toggle('se-changed', !same(next, was)); };
      range.type = 'range'; range.min = '0'; range.max = String(most); range.value = String(value); range.setAttribute('aria-label', label);
      input.name = key;
      const set = (from, other) => { const next = Math.max(0, Math.min(most, Math.round(Number(from.value) || 0))); other.value = String(next); show(next); onChange(next); };
      range.addEventListener('input', () => set(range, input));
      input.addEventListener('input', () => set(input, range));
      row.append(el(document, 'span', 'se-field-label', label), range, input);
      show(value);
      return row;
    }

    function toggle(pal, now, key, label, title) {
      const node = button(document, label, () => put(label, [pal], { [key]: Number(now[key]) ? 0 : 1 }), 'se-pal-toggle');
      node.dataset.toggle = key;
      node.title = title;
      node.setAttribute('aria-pressed', String(Boolean(Number(now[key]))));
      return node;
    }

    const skillName = id => { const row = rowOf(data, 'skills', id); return row ? { id: row[0], name: row[1], note: ELEMENTS[row[2]][0] } : { id, name: id }; };
    const skillChoices = () => view.skills ||= data.creatures.skills.map(row => ({ id: row[0], name: `${row[1]} (${ELEMENTS[row[2]][0]}${row[3] ? `, ${row[3]}` : ''}${row[0].startsWith('Unique_') ? ', of one species' : ''})` }));
    const passiveChoices = () => view.passives ||= data.creatures.passives.map(row => ({ id: row[0], name: `${row[1]}${row[3] ? `: ${row[3]}` : ''}`, rank: row[2] })).sort((a, b) => b.rank - a.rank || a.name.localeCompare(b.name));

    // A skill that is there, with its element; or an empty place to fill.
    function skillLine(id, onRemove) {
      const row = rowOf(data, 'skills', id);
      const node = el(document, 'div', 'se-pal-skill');
      node.style.setProperty('--pal', ELEMENTS[row?.[2] ?? 0][1]);
      const away = button(document, '×', onRemove, 'se-pal-remove');
      away.setAttribute('aria-label', `Remove ${row?.[1] || id}`);
      node.append(el(document, 'strong', '', row?.[1] || id), el(document, 'span', 'se-muted', row ? [ELEMENTS[row[2]][0], row[3] ? `power ${row[3]}` : '', row[4] ? `${row[4]} s` : ''].filter(Boolean).join(', ') : ''), away);
      return node;
    }
    function passiveLine(id, onRemove) {
      const row = rowOf(data, 'passives', id);
      const node = el(document, 'div', 'se-pal-skill se-pal-skill-passive');
      const away = button(document, '×', onRemove, 'se-pal-remove');
      away.setAttribute('aria-label', `Remove ${row?.[1] || id}`);
      node.append(passiveChip(id), el(document, 'span', 'se-muted', row?.[3] || ''), away);
      return node;
    }
    function adder(label, choices, taken, onPick) {
      const free = choices.filter(one => !taken.includes(one.id));
      return createPicker(document, { items: free, placeholder: label, label, onPick: one => { if (one) onPick(one.id); } }).box;
    }

    function statsRow(pal, now) {
      const row = el(document, 'div', 'se-pal-stats');
      const [values, was] = [stats(data, now), stats(data, pal)];
      if (!values) return row;
      ['Health', 'Attack', 'Defense'].forEach((name, at) => {
        const one = el(document, 'div', 'se-pal-stat');
        one.append(el(document, 'span', 'se-muted', name), el(document, 'strong', '', values[at].toLocaleString('en-US')));
        if (was && was[at] !== values[at]) one.append(el(document, 'span', values[at] > was[at] ? 'se-pal-up' : 'se-pal-down', `${values[at] > was[at] ? '+' : ''}${(values[at] - was[at]).toLocaleString('en-US')}`));
        row.append(one);
      });
      return row;
    }

    function onePal(pal) {
      const now = nowOf(pal);
      const row = kindOf(data, now);
      const nodes = [];
      let numbers = statsRow(pal, now);
      const typed = values => { put('Pal', [pal], values, 'typed'); const next = statsRow(pal, nowOf(pal)); numbers.replaceWith(next); numbers = next; const old = main.querySelector(`[data-pal="${pal.id}"]`); old?.replaceWith(card({ pal, now: nowOf(pal) }, found())); };

      const head = el(document, 'header', 'se-pal-head');
      const names = el(document, 'div', 'se-pal-names');
      const nick = el(document, 'input', 'se-pal-nick');
      nick.type = 'text'; nick.name = 'nick'; nick.maxLength = NAME_MOST; nick.value = now.nick; nick.placeholder = now.name; nick.setAttribute('aria-label', 'Nickname');
      nick.addEventListener('input', () => typed({ nick: nick.value }));
      const where = boxes.find(one => one.id === pal.box);
      names.append(nick, el(document, 'span', 'se-muted', [row ? `No. ${row[2]} ${now.name}` : now.name, elementsOf(data, now).map(at => ELEMENTS[at][0]).join(' and '), where ? `${where.name}, slot ${pal.slot + 1}` : ''].filter(Boolean).join(' · ')), badges(now));
      head.append(portrait(now, true), names);
      nodes.push(head, numbers);

      const quick = el(document, 'div', 'se-actions se-pal-quick');
      const perform = (label, values, icon) => button(document, label, () => put(label, [pal], values), 'se-small', icon);
      quick.append(perform('Perfect fighter', perfect(data), 'sword'), perform('Perfect worker', perfect(data, true), 'hammer'), perform('Heal', { heal: 1, food: row?.[7] ?? now.food, calm: 100 }, 'heart'));
      const back = button(document, 'As in the save', () => ctx.act('As in the save', form => { delete form.creatures?.[pal.id]; delete form.release?.[pal.id]; }), 'se-small');
      back.disabled = !ctx.form.creatures?.[pal.id] && !isOut(pal);
      quick.append(back);
      nodes.push(quick);

      // What it is.
      const identity = el(document, 'div', 'se-pal-grid');
      const kinds = view.kinds ||= data.creatures.kinds.map(one => ({ id: one[0], name: `${one[1]} (No. ${one[2]})` }));
      const species = createPicker(document, { items: kinds, value: row?.[0], placeholder: now.name, label: 'Species', onPick: one => { if (one) put('Species', [pal], { kind: one.id }); } });
      species.input.name = 'kind';
      const line = (label, node, changed) => { const one = el(document, 'div', 'se-field'); one.append(el(document, 'span', 'se-field-label', label), node); one.classList.toggle('se-changed', changed); return one; };
      const gender = select(document, GENDERS, String(now.gender), 'Gender');
      gender.addEventListener('change', () => put('Gender', [pal], { gender: Number(gender.value) }));
      identity.append(line('Level', stepper(document, { value: now.level, min: 1, max: data.creatures.most, label: 'Level', onChange: value => typed({ level: Number(value) || 1 }), shortcuts: [[`${data.creatures.highest}`, data.creatures.highest], [`${data.creatures.most}`, data.creatures.most]] }), !same(now.level, pal.level)),
        line('Gender', gender, !same(now.gender, pal.gender)));
      if (row) identity.append(line('Species', species.box, !same(now.kind, pal.kind)));
      const flags = el(document, 'div', 'se-pal-toggles');
      if (row) flags.append(toggle(pal, now, 'alpha', 'Alpha', 'Bigger, with 20% more health'), toggle(pal, now, 'lucky', 'Lucky', 'Shiny and as big as an alpha'));
      flags.append(toggle(pal, now, 'awake', 'Awakened', '10% more of everything, for the versions of the game that have it'));
      const stars = el(document, 'div', 'se-pal-stars');
      stars.setAttribute('role', 'group'); stars.setAttribute('aria-label', 'Stars');
      for (let at = 1; at <= STARS; at += 1) {
        const one = button(document, '★', () => put('Stars', [pal], { stars: Number(now.stars) === at ? at - 1 : at }), 'se-pal-star');
        one.setAttribute('aria-label', `${at} star${at > 1 ? 's' : ''}`);
        one.setAttribute('aria-pressed', String(Number(now.stars) >= at));
        stars.append(one);
      }
      flags.append(stars);
      // The game stops at four stars, the save does not: the partner skill keeps growing.
      const more = stepper(document, { value: now.stars, min: 0, max: data.creatures.stars, label: 'Stars of the partner skill', onChange: value => typed({ stars: Number(value) || 0 }), shortcuts: [['4', STARS], [String(data.creatures.stars), data.creatures.stars]] });
      const skins = [['', 'No skin'], ...data.creatures.skins, ...(now.skin && !rowOf(data, 'skins', now.skin) ? [[now.skin, now.skin]] : [])];
      const skin = select(document, skins, now.skin || '', 'Skin');
      skin.addEventListener('change', () => put('Skin', [pal], { skin: skin.value }));
      const dress = line('Skin', skin, !same(now.skin, pal.skin));
      dress.append(el(document, 'span', 'se-field-note', 'Any skin on any Pal. The shape of another species may look strange, or not show.'));
      identity.append(line('Stars of the partner skill', more, !same(now.stars, pal.stars)), dress);
      nodes.push(section('Pal', identity, flags));

      nodes.push(section('Talents (IVs)', ...now.talents.map((value, at) => slider(TALENTS[at], value, TALENT_MOST, pal.talents[at], next => typed({ talents: replaced(nowOf(pal).talents, at, next) }), `talent-${at}`))));
      nodes.push(section('Souls of the Statue of Power', ...now.souls.map((value, at) => slider(SOULS[at], value, SOUL_MOST, pal.souls[at], next => typed({ souls: replaced(nowOf(pal).souls, at, next) }), `soul-${at}`))));

      const passives = el(document, 'div', 'se-pal-skills');
      now.passives.forEach(id => passives.append(passiveLine(id, () => put('Passive skill', [pal], { passives: now.passives.filter(one => one !== id) }))));
      if (now.passives.length < 4) passives.append(adder(`Add a passive skill (${4 - now.passives.length} left)`, passiveChoices(), now.passives, id => put('Passive skill', [pal], { passives: [...now.passives, id] })));
      nodes.push(section('Passive skills', passives));

      const active = el(document, 'div', 'se-pal-skills');
      now.skills.forEach(id => active.append(skillLine(id, () => put('Active skill', [pal], { skills: now.skills.filter(one => one !== id) }))));
      if (now.skills.length < 3) active.append(adder(`Add an active skill (${3 - now.skills.length} left)`, skillChoices(), now.skills, id => put('Active skill', [pal], { skills: [...now.skills, id] })));
      nodes.push(section('Active skills', active));

      const learned = el(document, 'div', 'se-pal-skills');
      const known = el(document, 'div', 'se-pal-known');
      now.learned.forEach(id => { const chip = button(document, `${skillName(id).name} ×`, () => put('Known skill', [pal], { learned: now.learned.filter(one => one !== id) }), 'se-pal-known-one'); chip.title = 'Forget this skill'; known.append(chip); });
      learned.append(known, adder('Teach a skill', skillChoices(), now.learned, id => put('Known skill', [pal], { learned: [...now.learned, id] })));
      nodes.push(section(`Skills it knows (${now.learned.length})`, learned));

      const work = el(document, 'div', 'se-pal-work');
      const base = [...(row?.[8] || '0'.repeat(WORKS.length))].map(digit => parseInt(digit, 16));
      WORKS.forEach((name, at) => {
        const one = el(document, 'div', 'se-pal-work-one');
        one.classList.toggle('se-off', !base[at] && !Number(now.work[at]));
        one.classList.toggle('se-changed', !same(now.work[at], pal.work[at]));
        const total = base[at] + Number(now.work[at]);
        one.append(el(document, 'span', '', name), el(document, 'strong', '', String(total)));
        const set = value => put('Work', [pal], { work: replaced(now.work, at, Math.max(0, Math.min(WORK_MOST, value))) });
        const [less, more] = [button(document, '−', () => set(Number(now.work[at]) - 1), 'se-step'), button(document, '+', () => set(Number(now.work[at]) + 1), 'se-step')];
        less.setAttribute('aria-label', `Less: ${name}`); more.setAttribute('aria-label', `More: ${name}`);
        less.disabled = !Number(now.work[at]); more.disabled = Number(now.work[at]) >= WORK_MOST;
        one.append(less, more);
        work.append(one);
      });
      nodes.push(section('Work suitability', work));

      const trust = el(document, 'span', 'se-field-note', `${heartsOf(now.trust)} of 10 hearts`);
      nodes.push(section('State', slider('Trust', now.trust, data.creatures.trust, pal.trust, next => { trust.textContent = `${heartsOf(next)} of 10 hearts`; typed({ trust: next }); }, 'trust'), trust,
        slider('Food', Math.min(now.food, row?.[7] ?? 150), row?.[7] ?? 150, pal.food, next => typed({ food: next }), 'food'), slider('SAN', now.calm, 100, pal.calm, next => typed({ calm: next }), 'calm')));
      return nodes;
    }

    // ── Models, copies and release: for one Pal or for all of the selection ──
    function modelSection(pals) {
      const models = [...builtIn(data), ...mine];
      if (!models[Number(view.model)]) view.model = '0';
      const list = select(document, models.map((one, at) => [String(at), one.fixed ? one.name : `${one.name} (yours)`]), view.model, 'Model');
      list.addEventListener('change', () => { view.model = list.value; drawSide(); });
      const parts = el(document, 'div', 'se-pal-parts');
      const model = models[Number(view.model)];
      for (const [id, label, keys] of PARTS) {
        const box = el(document, 'label', 'se-check');
        const input = el(document, 'input');
        input.type = 'checkbox'; input.name = `part-${id}`; input.checked = view.parts.has(id); input.disabled = !keys.some(key => key in model.values);
        input.addEventListener('change', () => { if (input.checked) view.parts.add(id); else view.parts.delete(id); });
        box.append(input, el(document, 'span', '', label));
        parts.append(box);
      }
      const row = el(document, 'div', 'se-actions');
      const apply = button(document, pals.length > 1 ? `Apply to ${pals.length} Pals` : 'Apply this model', () => {
        const keys = PARTS.filter(([id]) => view.parts.has(id)).flatMap(part => part[2]).filter(key => key in model.values);
        put(`Model: ${model.name}`, pals, Object.fromEntries(keys.map(key => [key, model.values[key]])));
      }, 'btn-primary');
      apply.dataset.action = 'apply-model';
      row.append(apply);
      if (pals.length === 1) {
        const name = el(document, 'input', 'se-pal-model-name');
        name.type = 'text'; name.maxLength = 40; name.placeholder = 'Name of a new model'; name.setAttribute('aria-label', name.placeholder);
        const save = button(document, 'Save this Pal as a model', () => {
          const now = nowOf(pals[0]);
          const values = Object.fromEntries(PARTS.flatMap(part => part[2]).map(key => [key, now[key]]));
          mine.push({ name: name.value.trim() || now.nick || now.name, values });
          writeModels(mine);
          view.model = String(builtIn(data).length + mine.length - 1);
          drawSide();
        }, '');
        save.dataset.action = 'save-model';
        row.append(name, save);
      }
      if (!model.fixed) {
        const away = button(document, 'Delete this model', () => { mine.splice(mine.indexOf(model), 1); writeModels(mine); view.model = '0'; drawSide(); }, 'se-danger');
        away.dataset.action = 'delete-model';
        row.append(away);
      }
      return section('Models', list, parts, row);
    }

    function placesSection(pals) {
      const row = el(document, 'div', 'se-actions');
      const targets = boxes.filter(one => ['palbox', 'dimension', 'global'].includes(one.id)).map(one => [one.id, one.name]);
      const nodes = [];
      if (targets.length) {
        if (!targets.some(([id]) => id === view.to)) view.to = targets[0][0];
        const to = select(document, targets, view.to, 'Where the copies go');
        to.addEventListener('change', () => { view.to = to.value; });
        const count = items.numberInput(document, { value: view.copies || 1, min: 1, max: COPIES_MOST, label: 'Copies' });
        count.addEventListener('input', () => { view.copies = Math.max(1, Math.min(COPIES_MOST, Number(count.value) || 1)); });
        const add = button(document, 'Add copies', () => ctx.act('Add copies', form => { for (const pal of pals) (form.copies ||= []).push({ from: pal.id, to: view.to, count: view.copies || 1 }); }), '');
        add.dataset.action = 'copy';
        row.append(count, to, add);
      }
      const take = button(document, pals.length > 1 ? `Take ${pals.length} Pals to another save` : 'Take to another save', () => {
        bag.push(...pals.map(pal => ({ name: nowOf(pal).nick || nowOf(pal).name, level: pal.level, raw: pal.raw })));
        if (!writeBag(bag)) { bag.splice(-pals.length); view.bagFull = true; }
        drawSide();
      }, '');
      take.dataset.action = 'take';
      row.append(take);
      const out = pals.every(isOut);
      const release = button(document, out ? 'Keep it' : pals.length > 1 ? `Release ${pals.length} Pals` : 'Release', () => ctx.act('Release', form => { form.release ||= {}; for (const pal of pals) if (out) delete form.release[pal.id]; else form.release[pal.id] = true; }), out ? '' : 'se-danger');
      release.dataset.action = 'release';
      row.append(release);
      nodes.push(row, el(document, 'p', 'card-hint', 'A copy takes the changes made here. To get another species, copy a Pal, save, then change the species of the copy.'));
      return section('Copies and release', ...nodes);
    }

    // ── The bag: Pals of another save, or of another world ──
    function bagSection() {
      const targets = boxes.filter(one => ['palbox', 'dimension', 'global'].includes(one.id)).map(one => [one.id, one.name]);
      if (!bag.length || !targets.length) return [];
      if (!targets.some(([id]) => id === view.to)) view.to = targets[0][0];
      const to = select(document, targets, view.to, 'Where they go');
      to.addEventListener('change', () => { view.to = to.value; });
      const add = button(document, `Put ${bag.length === 1 ? 'it' : `the ${bag.length}`} here`, () => ctx.act('Pals from another save', form => { for (const one of bag) (form.copies ||= []).push({ from: one.raw, name: one.name, to: view.to, count: 1 }); }), 'btn-primary');
      add.dataset.action = 'put-bag';
      const empty = button(document, 'Empty the bag', () => { bag.splice(0); writeBag(bag); drawSide(); }, 'se-danger');
      const row = el(document, 'div', 'se-actions');
      row.append(to, add, empty);
      const names = el(document, 'p', 'card-hint', `${bag.slice(0, 12).map(one => `${one.name} (Lv. ${one.level})`).join(', ')}${bag.length > 12 ? `, and ${bag.length - 12} more` : ''}. As they were in their save: save your changes there before you take a Pal.`);
      return [section('Pals from another save', row, names)];
    }

    function drawSide() {
      const kept = side.querySelector('.se-scroll')?.scrollTop ?? view.side;
      const pals = chosen();
      const body = el(document, 'div', 'se-scroll se-pal-body');
      body.append(...bagSection());
      if (!pals.length) body.append(el(document, 'p', 'se-empty', 'Choose a Pal. Ctrl or Shift + click selects several.'));
      else if (pals.length === 1) body.append(...onePal(pals[0]), modelSection(pals), placesSection(pals));
      else {
        const quick = el(document, 'div', 'se-actions');
        const row = pal => kindOf(data, pal);
        quick.append(button(document, 'Heal them all', () => put('Heal them all', pals, now => ({ heal: 1, food: row(now)?.[7] ?? now.food, calm: 100 })), '', 'heart'),
          button(document, 'Every work at the top', () => put('Every work at the top', pals, { work: WORKS.map(() => WORK_MOST) }), '', 'hammer'));
        body.append(el(document, 'h4', '', `${pals.length} Pals selected`), quick, modelSection(pals), placesSection(pals));
      }
      side.replaceChildren(body);
      body.scrollTop = kept;
      body.addEventListener('scroll', () => { view.side = body.scrollTop; });
    }

    function draw() { drawMain(); drawSide(); }
    page.append(main, side);
    draw();
    return Object.assign(page, { redraw: draw });
  }

  return { sharePals, palsView, collectPals, listPals, palNow, stats, perfect, heartsOf };
});
