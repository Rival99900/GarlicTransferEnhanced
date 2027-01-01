// GarlicTransfer Enhanced 0.6.1: the character sheet and the world of the Save
// Editor (attributes, souls, bonfires, bosses, tendency...).
// The context, `ctx`, is the one of save_editor_items.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorViews = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
  const { el, button, stepper, numberInput, select, matching, timeInput } = items;
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const SVG = 'http://www.w3.org/2000/svg';
  const PANEL_STEP = 150;

  function svg(document, tag, attributes, ...children) {
    const node = document.createElementNS(SVG, tag);
    for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, String(value));
    node.append(...children);
    return node;
  }

  // Function = Attributes
  function attributesOf(character) {
    return character.fields.filter(entry => entry.group === 'Attributes' && entry.editable && entry.key !== 'Level' && !entry.options);
  }

  function valueOf(entry, form) {
    return entry.key in form.fields ? form.fields[entry.key] : entry.value;
  }

  // Function = Level Of
  // The level follows the attributes: shown as soon as one of them changes.
  function levelOf(character, form) {
    const level = character.fields.find(entry => entry.key === 'Level');
    if (!level) return null;
    const attributes = attributesOf(character);
    // Some games keep a level of its own, that can be typed.
    if (level.editable) return { value: Number(valueOf(level, form)), changed: Number(valueOf(level, form)) !== Number(level.value), max: level.max, note: level.note };
    const changed = attributes.some(entry => Number(valueOf(entry, form)) !== Number(entry.value));
    const sum = key => attributes.reduce((total, entry) => total + (Number(key(entry)) || 0), 0);
    const known = level.base !== undefined && attributes.length > 0;
    return { value: changed && known ? sum(entry => valueOf(entry, form)) - level.base : Number(level.value), changed,
      max: known ? sum(entry => entry.max) - level.base : level.max, note: level.note };
  }

  // Function = Level Ring
  function levelRing(document, level) {
    const part = Math.max(0, Math.min(1, level.value / level.max));
    const length = 2 * Math.PI * 34;
    const box = el(document, 'div', 'se-ring');
    box.title = level.note || '';
    box.append(svg(document, 'svg', { viewBox: '0 0 80 80', 'aria-hidden': 'true' },
      svg(document, 'circle', { cx: 40, cy: 40, r: 34, class: 'se-ring-track' }),
      svg(document, 'circle', { cx: 40, cy: 40, r: 34, class: 'se-ring-value', 'stroke-dasharray': `${part * length} ${length}` })),
    el(document, 'strong', '', String(level.value)), el(document, 'span', '', 'Level'));
    box.classList.toggle('se-changed', level.changed);
    return box;
  }

  // Function = Radar
  // The attributes as a shape: what they were, and what they will be.
  function radar(document, attributes, form) {
    const [size, middle, radius] = [300, 150, 100];
    const at = (index, part) => {
      const angle = (index / attributes.length) * 2 * Math.PI - Math.PI / 2;
      return [middle + Math.cos(angle) * radius * part, middle + Math.sin(angle) * radius * part];
    };
    const shape = parts => parts.map((part, index) => at(index, part).map(value => value.toFixed(1)).join(',')).join(' ');
    const part = (entry, value) => Math.max(0.02, Math.min(1, (Number(value) || 0) / entry.max));
    const picture = svg(document, 'svg', { viewBox: `0 0 ${size} ${size}`, class: 'se-radar', role: 'img', 'aria-label': 'Attributes of the character' });
    for (const ring of [0.25, 0.5, 0.75, 1]) picture.append(svg(document, 'polygon', { points: shape(attributes.map(() => ring)), class: 'se-radar-grid' }));
    attributes.forEach((entry, index) => {
      const [x, y] = at(index, 1);
      picture.append(svg(document, 'line', { x1: middle, y1: middle, x2: x, y2: y, class: 'se-radar-grid' }));
    });
    picture.append(svg(document, 'polygon', { points: shape(attributes.map(entry => part(entry, entry.value))), class: 'se-radar-before' }),
      svg(document, 'polygon', { points: shape(attributes.map(entry => part(entry, valueOf(entry, form)))), class: 'se-radar-now' }));
    attributes.forEach((entry, index) => {
      const [x, y] = at(index, 1.17);
      const [dotX, dotY] = at(index, part(entry, valueOf(entry, form)));
      const anchor = Math.abs(x - middle) < 12 ? 'middle' : x > middle ? 'start' : 'end';
      picture.append(svg(document, 'circle', { cx: dotX, cy: dotY, r: 3, class: 'se-radar-dot' }),
        svg(document, 'text', { x, y: y + 4, 'text-anchor': anchor, class: 'se-radar-label' }, entry.label.slice(0, 3)));
    });
    return picture;
  }

  // Function = Character View
  function characterView(document, ctx) {
    const { character } = ctx;
    const box = el(document, 'section', 'se-character-view');
    const attributes = attributesOf(character);
    const set = (entry, value) => ctx.typed(`field ${entry.key}`, form => { form.fields[entry.key] = value; });
    if (character.presets?.some(preset => preset.icon !== 'trophy')) box.append(presetsView(document, ctx));
    if (character.presets?.some(preset => preset.icon === 'trophy')) box.append(trophiesView(document, ctx));

    if (attributes.length) {
      const card = el(document, 'section', 'card se-attributes');
      const picture = el(document, 'div', 'se-radar-box');
      const rows = el(document, 'div', 'se-attribute-list');
      const redraw = () => picture.replaceChildren(radar(document, attributes, ctx.form));
      const head = el(document, 'header', 'se-card-head');
      const all = (name, value) => button(document, name, () => ctx.act(name, form => { for (const entry of attributes) form.fields[entry.key] = String(value(entry)); }), 'se-small');
      head.append(el(document, 'h4', '', 'Attributes'), ...(attributes.every(entry => entry.max > 40) ? [all('All to 40', () => 40)] : []), all('All to the maximum', entry => entry.max),
        all('Back to the save', entry => entry.value));
      for (const entry of attributes) {
        const row = el(document, 'div', 'se-attribute');
        const value = valueOf(entry, ctx.form);
        const range = el(document, 'input', 'se-range');
        range.type = 'range';
        range.min = String(entry.min);
        range.max = String(entry.max);
        range.value = String(value);
        range.setAttribute('aria-label', `${entry.label}, slider`);
        const paint = now => {
          range.style.setProperty('--se-part', String(Math.max(0, Math.min(1, (Number(now) - entry.min) / (entry.max - entry.min)))));
          row.classList.toggle('se-changed', Number(now) !== Number(entry.value));
        };
        const steps = stepper(document, { value, min: entry.min, max: entry.max, label: entry.label, onChange: next => { range.value = next; paint(next); set(entry, next); redraw(); } });
        steps.querySelector('input').name = entry.key;
        range.addEventListener('input', () => { steps.querySelector('input').value = range.value; paint(range.value); set(entry, range.value); redraw(); });
        paint(value);
        row.append(el(document, 'span', 'se-attribute-name', entry.label), range, steps);
        rows.append(row);
      }
      redraw();
      card.append(head, picture, rows);
      box.append(card);
    }

    const groups = new Map();
    for (const entry of character.fields) {
      if (attributes.includes(entry) || (entry.key === 'Level' && !entry.editable)) continue;
      if (!groups.has(entry.group)) groups.set(entry.group, []);
      groups.get(entry.group).push(entry);
    }
    for (const [group, entries] of groups) {
      const card = el(document, 'section', 'card se-sheet');
      const grid = el(document, 'div', 'se-field-grid');
      const head = el(document, 'header', 'se-card-head');
      head.append(el(document, 'h4', '', group));
      for (const entry of entries) grid.append(fieldView(document, ctx, entry, set));
      card.append(head, grid);
      box.append(card);
    }
    return box;
  }

  // Function = Presets View
  // Buttons that fill many values at once: god mode, infinite ammo, trophies...
  function presetsView(document, ctx) {
    const { character } = ctx;
    const card = el(document, 'section', 'card se-presets');
    const head = el(document, 'header', 'se-card-head');
    const grid = el(document, 'div', 'se-preset-grid');
    head.append(el(document, 'h4', '', 'Quick changes'), el(document, 'span', 'se-muted', 'Nothing is written before you save, and each change can be undone.'));
    const quick = character.presets.filter(preset => preset.icon !== 'trophy');
    for (const preset of quick) {
      const done = items.isApplied(character, ctx.form, preset.changes);
      const node = button(document, '', () => ctx.act(preset.name, form => items.applyPreset(form, preset.changes)), 'se-preset');
      const text = el(document, 'span', 'se-preset-text');
      text.append(el(document, 'strong', '', preset.name), el(document, 'span', 'se-field-note', preset.note));
      node.dataset.preset = preset.id;
      node.disabled = done;
      node.append(icons.icon(document, done ? 'check' : preset.icon), text);
      if (done) node.title = 'Already in your changes';
      grid.append(node);
    }
    card.append(head, grid);
    return card;
  }

  // Function = Trophies View
  // One line for each trophy: tick the ones you want. A trophy that needs many
  // things (every ring, every record...) opens on its own list.
  function trophiesView(document, ctx) {
    const { character, view } = ctx;
    const trophies = character.presets.filter(preset => preset.icon === 'trophy');
    const card = el(document, 'section', 'card se-trophies');
    const head = el(document, 'header', 'se-card-head');
    const rows = el(document, 'div', 'se-trophy-list');
    const open: Set<string> = view.trophies ||= new Set();
    const applied = changes => items.isApplied(character, ctx.form, changes);
    const chosen = trophies.filter(preset => applied(preset.changes));
    const tools = el(document, 'div', 'se-line');
    const all = button(document, 'Select all', () => ctx.act('Select all', form => { for (const preset of trophies) items.applyPreset(form, preset.changes); }), 'se-small');
    const none = button(document, 'Select none', () => ctx.act('Select none', form => { for (const preset of trophies) items.takeBack(form, preset.changes); }), 'se-small');
    all.disabled = chosen.length === trophies.length;
    none.disabled = !chosen.length;
    tools.append(el(document, 'span', 'se-muted', `${chosen.length} / ${trophies.length}`), all, none);
    head.append(el(document, 'h4', '', 'Trophies'), tools);

    function tick(name, checked, change, partly = false) {
      const input = el(document, 'input');
      input.type = 'checkbox';
      input.checked = checked;
      input.indeterminate = partly;
      input.setAttribute('aria-label', name);
      input.addEventListener('change', () => ctx.act(name, form => (input.checked ? items.applyPreset : items.takeBack)(form, change)));
      return input;
    }

    for (const preset of trophies) {
      const pieces = items.pieces(character, preset.changes);
      const done = pieces.filter(piece => applied(piece.changes)).length;
      const row = el(document, 'div', 'se-trophy');
      const label = el(document, 'label', 'se-trophy-main');
      const text = el(document, 'span', 'se-preset-text');
      row.dataset.preset = preset.id;
      row.classList.toggle('se-changed', done > 0 && done === pieces.length);
      text.append(el(document, 'strong', '', preset.name), el(document, 'span', 'se-field-note', preset.note));
      label.append(tick(preset.name, done > 0 && done === pieces.length, preset.changes, done > 0 && done < pieces.length), icons.icon(document, 'trophy'), text);
      row.append(label);
      if (pieces.length > 1) {
        const id = `${preset.id}`;
        const more = button(document, `${done} / ${pieces.length}`, () => { if (!open.delete(id)) open.add(id); list.hidden = !open.has(id); more.setAttribute('aria-expanded', String(!list.hidden)); }, 'se-small se-trophy-more');
        const list = el(document, 'div', 'se-trophy-pieces');
        more.title = 'Choose one by one';
        more.prepend(icons.icon(document, 'list'));
        list.hidden = !open.has(id);
        more.setAttribute('aria-expanded', String(!list.hidden));
        list.append(...pieces.map(piece => {
          const line = el(document, 'label', 'se-check');
          line.append(tick(piece.label, applied(piece.changes), piece.changes), el(document, 'span', '', piece.label));
          return line;
        }));
        row.append(more, list);
      }
      rows.append(row);
    }
    card.append(head, rows);
    if (character.trophyNote) card.append(el(document, 'p', 'se-tip', character.trophyNote));
    card.append(el(document, 'p', 'se-tip', 'Only the game gives a trophy, when it checks its condition: load the save, then play until it does (finish the last part, pick up one more item). Trophies earned too fast can be seen on your PSN profile: it is your choice.'));
    return card;
  }

  // Function = Field View
  function fieldView(document, ctx, entry, set) {
    const field = el(document, 'div', 'se-field');
    const value = valueOf(entry, ctx.form);
    let input, risk;
    const mark = now => {
      field.classList.toggle('se-changed', String(now) !== String(entry.value));
      if (risk) risk.hidden = !(Number(now) > entry.risky);
    };
    const change = now => { mark(now); set(entry, now); };
    field.append(el(document, 'span', 'se-field-label', entry.label));
    if (entry.time) {
      const time = timeInput(document, { value: Number(value), max: entry.max, label: entry.label, name: entry.key, onChange: change });
      input = time.total;
      field.append(time);
    } else if (entry.options) {
      input = select(document, entry.options.map((name, index) => [index, name]), value, entry.label);
      input.addEventListener('change', () => change(input.value));
      field.append(input);
    } else if (typeof entry.value === 'string' || entry.key === 'Name') {
      input = el(document, 'input');
      input.type = 'text';
      input.maxLength = entry.max;
      input.value = value;
      input.dataset.youtubePrivate = '';
      input.setAttribute('aria-label', entry.label);
      input.addEventListener('input', () => change(input.value));
      field.append(input);
    } else if (entry.max > 999) {
      input = numberInput(document, { value, min: entry.min, max: entry.max, label: entry.label });
      input.addEventListener('input', () => change(input.value));
      const line = el(document, 'div', 'se-line');
      line.append(input);
      if (entry.editable && entry.max > 9999) line.append(button(document, 'Max', () => { input.value = String(entry.max); change(input.value); }, 'se-small'));
      if (entry.editable && entry.jumps) {
        line.classList.add('se-jumps');
        for (const jump of entry.jumps) line.append(button(document, `+${jump.toLocaleString('en-US')}`, () => { input.value = String(Math.min(entry.max, (Number(input.value) || 0) + jump)); change(input.value); }, 'se-small'));
      }
      field.append(line);
    } else {
      const steps = stepper(document, { value, min: entry.min, max: entry.max, label: entry.label, onChange: change });
      input = steps.querySelector('input');
      if (!entry.editable) for (const node of steps.querySelectorAll('button')) node.disabled = true;
      field.append(steps);
    }
    input.name = entry.key;
    input.disabled = !entry.editable;
    if (entry.note) field.append(el(document, 'span', 'se-field-note', entry.note));
    if (entry.risk) { risk = el(document, 'span', 'se-field-note se-field-risk', entry.risk); field.append(risk); }
    mark(value);
    return field;
  }

  // Function = World View
  // Every panel of the save: its progress on the left, its lines on the right.
  function worldView(document, ctx) {
    const { character, view } = ctx;
    const box = el(document, 'section', 'se-world');
    const nav = el(document, 'nav', 'se-world-nav');
    const main = el(document, 'section', 'card se-panel');
    const panels = character.panels || [];
    nav.setAttribute('aria-label', 'World');
    if (!panels.some(panel => panel.id === view.panel)) view.panel = panels[0]?.id;
    const valueIn = (panel, entry) => ctx.form.panels[panel.id]?.[entry.key] ?? entry.value;
    const done = (panel, entry) => (entry.options ? Number(valueIn(panel, entry)) !== Number(entry.value) : Boolean(Number(valueIn(panel, entry))));
    const counted = panel => !panel.entries.some(entry => entry.slider || entry.options || entry.time);

    function drawNav() {
      nav.replaceChildren(...panels.map(panel => {
        const part = panel.entries.filter(entry => done(panel, entry)).length;
        const node = button(document, panel.title, () => { view.panel = panel.id; view.panelFilter = ''; view.panelShow = 'all'; draw(); }, 'se-world-item');
        node.dataset.panel = panel.id;
        node.setAttribute('aria-pressed', String(panel.id === view.panel));
        if (counted(panel)) {
          const bar = el(document, 'span', 'se-gauge');
          bar.style.setProperty('--se-part', String(part / Math.max(1, panel.entries.length)));
          node.append(el(document, 'span', 'se-world-count', `${part} / ${panel.entries.length}`), bar);
        } else node.append(el(document, 'span', 'se-world-count', String(panel.entries.length)));
        return node;
      }));
    }

    function entryView(panel, entry) {
      const change = value => { ctx.typed(`panel ${panel.id} ${entry.key}`, form => { (form.panels[panel.id] ||= {})[entry.key] = value; }); drawNav(); };
      const now = valueIn(panel, entry);
      if (entry.toggle) {
        const label = el(document, 'label', 'se-check');
        const input = el(document, 'input');
        input.type = 'checkbox';
        input.name = entry.key;
        input.checked = Boolean(Number(now));
        input.disabled = Boolean(entry.fixed);
        const mark = () => label.classList.toggle('se-changed', Number(input.checked) !== Number(entry.value));
        input.addEventListener('change', () => { mark(); change(input.checked ? 1 : 0); });
        mark();
        const words = el(document, 'span', '', entry.label);
        if (entry.note) words.append(el(document, 'small', 'se-field-note', entry.note));
        label.append(input, words);
        return label;
      }
      const field = el(document, 'div', entry.slider ? 'se-field se-tendency' : 'se-field');
      const mark = value => field.classList.toggle('se-changed', Number(value) !== Number(entry.value));
      const send = value => { mark(value); change(value); };
      mark(now);
      field.append(el(document, 'span', 'se-field-label', entry.label));
      if (entry.time) {
        field.append(timeInput(document, { value: Number(now), max: entry.max, label: entry.label, name: entry.key, onChange: send }));
      } else if (entry.options) {
        const names = entry.options.map((name, index) => [index, name]);
        if (Number(entry.value) < 0) names.unshift([-1, entry.none || 'Not met yet']);
        const input = select(document, names, now, entry.label);
        input.name = entry.key;
        input.addEventListener('change', () => send(Number(input.value)));
        field.append(input);
      } else if (entry.slider) {
        const range = el(document, 'input', 'se-range');
        range.type = 'range'; range.min = String(entry.min); range.max = String(entry.max); range.value = String(now);
        range.setAttribute('aria-label', `${entry.label}, slider`);
        const steps = stepper(document, { value: now, min: entry.min, max: entry.max, label: entry.label, onChange: value => { range.value = value; send(value); } });
        steps.querySelector('input').name = entry.key;
        range.addEventListener('input', () => { steps.querySelector('input').value = range.value; send(range.value); });
        const names = el(document, 'div', 'se-slider-names');
        const last = entry.slider.length - 1;
        names.append(...entry.slider.map((name, index) => button(document, name, () => {
          range.value = String(entry.min + ((entry.max - entry.min) * index) / last);
          steps.querySelector('input').value = range.value;
          send(range.value);
        }, 'link-button')));
        field.append(steps, range, names);
      } else {
        const steps = stepper(document, { value: now, min: entry.min, max: entry.max, label: entry.label, onChange: send });
        steps.querySelector('input').name = entry.key;
        field.append(steps);
      }
      if (entry.note) field.append(el(document, 'span', 'se-field-note', entry.note));
      return field;
    }

    function drawPanel() {
      const panel = panels.find(other => other.id === view.panel);
      if (!panel) { main.replaceChildren(el(document, 'p', 'card-hint', 'Nothing to show for this character.')); return; }
      main.dataset.panel = panel.id;
      const head = el(document, 'header', 'se-card-head');
      head.append(el(document, 'h4', '', panel.title));
      if (panel.file) head.append(el(document, 'code', 'se-panel-file', panel.file));
      const tools = el(document, 'div', 'se-toolbar');
      const body = el(document, 'div', 'se-scroll se-panel-body');
      const toggles = panel.entries.every(entry => entry.toggle);
      const plain = panel.entries.every(entry => !entry.toggle && !entry.options && !entry.slider && !entry.time);
      const listed = () => matching(panel.entries, view.panelFilter).filter(entry => !view.panelShow || view.panelShow === 'all' || done(panel, entry) === (view.panelShow === 'done'));
      const setAll = (name, entries, value) => ctx.act(`${panel.title}: ${name}`, form => { for (const entry of entries) if (!entry.fixed) (form.panels[panel.id] ||= {})[entry.key] = value; });

      if (panel.entries.length > 8) {
        const search = el(document, 'input', 'se-search');
        search.type = 'search';
        search.value = view.panelFilter;
        search.placeholder = `Search in ${panel.title.toLowerCase()}`;
        search.setAttribute('aria-label', search.placeholder);
        search.addEventListener('input', () => { view.panelFilter = search.value; fill(); });
        tools.append(search);
      }
      if (counted(panel) && panel.entries.length > 8) {
        const show = select(document, [['all', 'All'], ['done', 'Done'], ['left', 'Not done']], view.panelShow || 'all', 'What to show');
        show.addEventListener('change', () => { view.panelShow = show.value; fill(); });
        tools.append(show);
      }
      if (toggles && panel.entries.length > 1) {
        tools.append(button(document, 'Tick all listed', () => setAll('tick all', listed(), 1)), button(document, 'Untick all listed', () => setAll('untick all', listed(), 0)));
      } else if (plain && panel.entries.length > 1) {
        const first = panel.entries[0];
        const value = numberInput(document, { value: Math.max(1, first.value), min: first.min, max: first.max, label: `Value for every listed line of ${panel.title}` });
        tools.append(value, button(document, 'Set all listed', () => setAll('set all', listed(), value.value)));
      }

      function fill() {
        const groups = new Map();
        const found = listed();
        for (const entry of found) {
          if (!groups.has(entry.group || '')) groups.set(entry.group || '', []);
          groups.get(entry.group || '').push(entry);
        }
        const parts = [...groups].map(([group, entries]) => () => {
          const grid = el(document, 'div', toggles ? 'se-check-grid' : 'se-field-grid');
          grid.append(...entries.map(entry => entryView(panel, entry)));
          if (!group) return [grid];
          const title = el(document, 'header', 'se-panel-group');
          title.append(el(document, 'h5', '', group));
          if (toggles && entries.length > 1) {
            title.append(el(document, 'span', 'se-muted', `${entries.filter(entry => done(panel, entry)).length} / ${entries.length}`),
              button(document, 'Tick', () => setAll(`tick ${group}`, entries, 1), 'link-button'), button(document, 'Untick', () => setAll(`untick ${group}`, entries, 0), 'link-button'));
          }
          return [title, grid];
        });
        // The groups are drawn as the list scrolls: a game can have 400 lines.
        let next = 0;
        let drawn = 0;
        const more = () => {
          const goal = drawn + PANEL_STEP;
          while (next < parts.length && drawn < goal) { drawn += [...groups.values()][next].length; body.append(...parts[next]()); next += 1; }
        };
        body.replaceChildren();
        more();
        if (!found.length) body.append(el(document, 'p', 'se-empty', 'Nothing with this name.'));
        body.onscroll = () => {
          view.scroll[`panel ${panel.id}`] = body.scrollTop;
          if (next < parts.length && body.scrollTop + body.clientHeight > body.scrollHeight - 500) more();
        };
      }
      fill();
      main.replaceChildren(head, ...(panel.note ? [el(document, 'p', 'card-hint', panel.note)] : []), tools, body);
      body.scrollTop = view.scroll[`panel ${panel.id}`] || 0;
    }

    function draw() { drawNav(); drawPanel(); }
    if (panels.length > 1) box.append(nav); else box.classList.add('se-single');
    box.append(main);
    draw();
    return Object.assign(box, { redraw: draw });
  }

  // Function = Tips View
  // What helps in the game itself: codes of the safes, puzzles, trophies.
  function tipsView(document, ctx) {
    const box = el(document, 'section', 'se-tips');
    const search = el(document, 'input', 'se-search');
    search.type = 'search';
    search.placeholder = 'Search a place, a code, a trophy';
    search.value = ctx.view.tipsFilter || '';
    search.setAttribute('aria-label', search.placeholder);
    const lists = el(document, 'div', 'se-tips-lists');
    function draw() {
      const wanted = search.value.trim().toLowerCase();
      const shown = ctx.data.tips.map(({ title, lines }) => ({ title, lines: lines.filter(line => `${title} ${line.join(' ')}`.toLowerCase().includes(wanted)) })).filter(section => section.lines.length);
      lists.replaceChildren(...shown.map(({ title, lines }) => {
        const card = el(document, 'section', 'card');
        const list = el(document, 'dl');
        for (const [name, text] of lines) list.append(el(document, 'dt', '', name), el(document, 'dd', '', text));
        card.append(el(document, 'h4', '', title), list);
        return card;
      }), ...(shown.length ? [] : [el(document, 'p', 'se-empty', 'Nothing with these words.')]));
    }
    search.addEventListener('input', () => { ctx.view.tipsFilter = search.value; draw(); });
    box.append(el(document, 'p', 'se-tip', 'These answers give the solutions: look only at what you need.'), search, lists);
    draw();
    return box;
  }

  return { characterView, worldView, tipsView, levelOf, levelRing, attributesOf };
});
