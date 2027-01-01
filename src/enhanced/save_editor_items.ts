// GarlicTransfer Enhanced 0.6.1: the parts of the Save Editor page that show
// the items: the inventory and the storage box side by side, the inspector of
// what is selected, and the catalogue to add or replace an item.
//
// Nothing here writes a save: every part changes the `form` of its context,
// and the page turns the form into changes (save_editor_page, collectChanges).
//
// The context, `ctx`:
//   character, data      what the editor read in the save
//   form                 the changes so far
//   view                 filters and choices, kept while the page is drawn again
//   loadCatalog()        every item of the game, by category
//   act(name, change)    does a change that can be undone, then draws again
//   typed(name, change)  the same while typing: the fields are not drawn again
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorItems = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const pictures = root?.GarlicSaveEditorPictures || require('./save_editor_pictures.js');
  const LIST_LIMIT = 200;
  const ENDLESS = 999999999; // rounds in a magazine: infinite ammo without reloading
  // The older games keep fewer rounds: 255 or 999 run out.
  const endless = item => item.max >= 0xFFFF;
  const STEP = 180; // items drawn at once
  const ALL = 'All';
  const SORTS = [['save', 'Save order'], ['name', 'Name'], ['category', 'Kind'], ['level', 'Highest upgrade'], ['quantity', 'Quantity']];

  // Function = Element
  function el(document, tag, className?, text?) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  // Function = Button
  function button(document, text, onClick, className = '', icon = '') {
    const node = el(document, 'button', className, icon ? undefined : text);
    node.type = 'button';
    if (icon) node.append(icons.icon(document, icon), el(document, 'span', '', text));
    node.addEventListener('click', onClick);
    return node;
  }

  // Function = Number Input
  function numberInput(document, { value, min = 0, max = undefined, label = '' }) {
    // 999999999 needs more room than 99.
    const input = el(document, 'input', max > 9999 ? 'se-qty se-wide' : 'se-qty');
    input.type = 'number';
    input.min = String(min);
    if (max !== undefined) input.max = String(max);
    input.step = '1';
    input.value = String(value);
    if (label) input.setAttribute('aria-label', label);
    return input;
  }

  // Function = Select
  function select(document, options, value, label) {
    const node = el(document, 'select');
    if (label) node.setAttribute('aria-label', label);
    for (const [key, text] of options) node.append(new document.defaultView.Option(text, key));
    node.value = String(value);
    return node;
  }

  // Function = Stepper
  // A number with - and + around it, and shortcuts ("Max") after it.
  function stepper(document, { value, min = 0, max, label, onChange, shortcuts = [] }: any) {
    const box = el(document, 'div', 'se-stepper');
    const input = numberInput(document, { value, min, max, label });
    const set = next => { input.value = String(Math.max(min, Math.min(max ?? Infinity, next))); onChange(input.value); };
    const less = button(document, '−', () => set((Number(input.value) || 0) - 1), 'se-step');
    const more = button(document, '+', () => set((Number(input.value) || 0) + 1), 'se-step');
    less.setAttribute('aria-label', `Less: ${label}`);
    more.setAttribute('aria-label', `More: ${label}`);
    input.addEventListener('input', () => onChange(input.value));
    box.append(less, input, more, ...shortcuts.map(([text, next]) => button(document, text, () => set(next), 'se-small')));
    return box;
  }

  // Function = Hours
  function hours(seconds) {
    const [value, two] = [Math.max(0, Math.floor(Number(seconds) || 0)), part => String(part).padStart(2, '0')];
    return `${Math.floor(value / 3600)}:${two(Math.floor(value / 60) % 60)}:${two(value % 60)}`;
  }

  // Function = Time Input
  // Seconds, typed as hours, minutes and seconds.
  function timeInput(document, { value, max, label, name = '', onChange }) {
    const box = el(document, 'div', 'se-time');
    const parts = [Math.floor(value / 3600), Math.floor(value / 60) % 60, value % 60];
    const inputs = [['h', Math.floor(max / 3600)], ['min', 59], ['s', 59]].map(([unit, highest], index) => {
      const input = numberInput(document, { value: parts[index], max: highest, label: `${label}, ${unit}` });
      input.dataset.unit = String(unit);
      const cell = el(document, 'label', 'se-time-part');
      cell.append(input, el(document, 'span', 'se-muted', unit));
      box.append(cell);
      return input;
    });
    // The whole number, for the tests and the readers of the form.
    const total = el(document, 'input');
    Object.assign(total, { type: 'hidden', name, value: String(value) });
    box.append(total);
    for (const input of inputs) {
      input.addEventListener('input', () => {
        const [hour, minute, second] = inputs.map(other => Math.max(0, Math.min(Number(other.value) || 0, Number(other.max))));
        total.value = String(Math.min(max, hour * 3600 + minute * 60 + second));
        onChange(total.value);
      });
    }
    return Object.assign(box, { total });
  }

  // Function = Apply Preset
  // What a button of the save editor changes goes in the form with the rest:
  // every value can still be changed or undone before Save.
  function applyPreset(form, changes) {
    for (const ref of changes.remove || []) { forget(form, ref); form.remove[ref] = true; }
    for (const part of ['fields', 'quantities', 'levels', 'infusions']) {
      for (const [key, value] of Object.entries<any>(changes[part] || {})) if (!form.remove[key]) form[part][key] = part === 'infusions' ? Number(value) : String(value);
    }
    for (const [id, values] of Object.entries<any>(changes.panels || {})) Object.assign(form.panels[id] ||= {}, values);
    for (const [ref, values] of Object.entries<any>(changes.effects || {})) if (!form.remove[ref]) Object.assign(form.effects[ref] ||= {}, values);
    for (const [ref, parts] of Object.entries<any>(changes.workshop || {})) Object.assign((form.workshop ||= {})[ref] ||= {}, parts);
    for (const item of changes.add || []) if (!form.add.some(other => other.id === item.id && other.category === item.category)) form.add.push({ ...item });
  }

  // Function = Is Applied
  function isApplied(character, form, changes) {
    const same = (part, value, key, now) => String(form[part][key] ?? now) === String(value);
    const field = key => character.fields.find(entry => entry.key === key)?.value;
    const item = key => character.inventory.find(entry => entry.ref === key) || {};
    return Object.entries(changes.fields || {}).every(([key, value]) => same('fields', value, key, field(key)))
      && Object.entries(changes.quantities || {}).every(([key, value]) => same('quantities', value, key, item(key).quantity))
      && Object.entries(changes.levels || {}).every(([key, value]) => same('levels', value, key, item(key).level))
      && Object.entries<any>(changes.effects || {}).every(([ref, values]) => Object.entries(values).every(([key, value]) => Number(form.effects[ref]?.[key] ?? item(ref).effects?.find(entry => entry.key === key)?.value) === Number(value)))
      && Object.entries<any>(changes.panels || {}).every(([id, values]) => Object.entries(values).every(([key, value]) => String(form.panels[id]?.[key] ?? character.panels?.find(panel => panel.id === id)?.entries.find(entry => String(entry.key) === key)?.value) === String(value)))
      && Object.entries<any>(changes.workshop || {}).every(([ref, parts]) => Object.entries<any>(parts).every(([socket, part]) => {
        const now = form.workshop?.[ref] && socket in form.workshop[ref] ? form.workshop[ref][socket] : character.workshop?.find(gun => gun.ref === ref)?.sockets.find(one => one.id === socket)?.now;
        return now?.code === part.code && now?.level === part.level;
      }))
      && (changes.remove || []).every(ref => form.remove[ref])
      && (changes.add || []).every(entry => form.add.some(other => other.id === entry.id && other.category === entry.category));
  }

  // Function = Take Back
  // The opposite of applyPreset: these values are the ones of the save again.
  function takeBack(form, changes) {
    for (const ref of changes.remove || []) delete form.remove[ref];
    for (const part of ['fields', 'quantities', 'levels', 'infusions']) for (const key of Object.keys(changes[part] || {})) delete form[part][key];
    for (const part of ['panels', 'effects', 'workshop']) {
      for (const [id, values] of Object.entries<any>(changes[part] || {})) {
        for (const key of Object.keys(values)) if (form[part]?.[id]) delete form[part][id][key];
      }
    }
    for (const item of changes.add || []) {
      const at = form.add.findIndex(other => other.id === item.id && other.category === item.category);
      if (at >= 0) form.add.splice(at, 1);
    }
  }

  // Function = Pieces
  // The changes of a preset one by one, each with its name.
  function pieces(character, changes) {
    const found: { label: string, changes: any }[] = [];
    const field = key => character.fields.find(entry => entry.key === key)?.label || key;
    const item = ref => character.inventory.find(entry => entry.ref === ref)?.name || ref;
    for (const [key, value] of Object.entries<any>(changes.fields || {})) found.push({ label: field(key), changes: { fields: { [key]: value } } });
    for (const part of ['quantities', 'levels', 'infusions']) {
      for (const [ref, value] of Object.entries<any>(changes[part] || {})) found.push({ label: item(ref), changes: { [part]: { [ref]: value } } });
    }
    for (const [id, values] of Object.entries<any>(changes.panels || {})) {
      const panel = character.panels?.find(other => other.id === id);
      for (const [key, value] of Object.entries<any>(values)) {
        const label = panel?.entries.find(entry => String(entry.key) === key)?.label;
        found.push({ label: label ? (Object.keys(changes.panels).length > 1 ? `${panel.title}: ${label}` : label) : panel?.title || id, changes: { panels: { [id]: { [key]: value } } } });
      }
    }
    for (const [ref, parts] of Object.entries<any>(changes.workshop || {})) found.push({ label: character.workshop?.find(gun => gun.ref === ref)?.name || ref, changes: { workshop: { [ref]: parts } } });
    for (const entry of changes.add || []) found.push({ label: entry.name || String(entry.id), changes: { add: [entry] } });
    for (const ref of changes.remove || []) found.push({ label: item(ref), changes: { remove: [ref] } });
    return found;
  }

  // Function = Matching
  // Every word typed must be in the name, in any order.
  function matching(items, text) {
    const words = String(text || '').trim().toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return items;
    return items.filter(item => {
      const name = `${item.name || item.label} ${item.group || ''} ${item.note || ''}`.toLowerCase();
      return words.every(word => name.includes(word));
    });
  }

  // Function = Item Picker
  // A search field with its own scrollable list, in the style of the app
  // (the list of a browser datalist cannot be styled).
  let pickers = 0;
  function createPicker(document, { items = [], value = null, placeholder = 'Search an item', label = 'Item', onPick = (..._: any[]) => {}, onType = (..._: any[]) => {} }) {
    const state = { items, chosen: null, active: -1, shown: [] };
    const box = el(document, 'div', 'se-picker');
    const input = el(document, 'input', 'se-picker-input');
    const list = el(document, 'ul', 'se-picker-list');
    const id = `sePicker${pickers += 1}`;
    input.type = 'text';
    input.placeholder = placeholder;
    input.autocomplete = 'off';
    input.spellcheck = false;
    input.setAttribute('role', 'combobox');
    input.setAttribute('aria-label', label);
    input.setAttribute('aria-expanded', 'false');
    input.setAttribute('aria-controls', id);
    input.setAttribute('aria-autocomplete', 'list');
    list.id = id;
    list.hidden = true;
    list.setAttribute('role', 'listbox');
    list.setAttribute('aria-label', label);
    box.append(input, list);

    function open(filter) {
      const found = matching(state.items, filter);
      state.shown = found.slice(0, LIST_LIMIT);
      list.replaceChildren(...state.shown.map((item, index) => {
        const row = el(document, 'li', 'se-picker-item', item.name);
        row.id = `${id}-${index}`;
        row.setAttribute('role', 'option');
        row.setAttribute('aria-selected', String(state.chosen === item));
        row.addEventListener('mousedown', event => { event.preventDefault(); pick(item); });
        return row;
      }));
      if (!found.length) list.append(el(document, 'li', 'se-picker-note', 'No item with this name.'));
      else if (found.length > LIST_LIMIT) list.append(el(document, 'li', 'se-picker-note', `${found.length - LIST_LIMIT} more: type a part of the name.`));
      list.hidden = false;
      input.setAttribute('aria-expanded', 'true');
      highlight(state.shown.indexOf(state.chosen));
    }

    function close() {
      list.hidden = true;
      state.active = -1;
      input.setAttribute('aria-expanded', 'false');
      input.removeAttribute('aria-activedescendant');
    }

    function highlight(index) {
      state.active = index;
      [...list.querySelectorAll('.se-picker-item')].forEach((row, position) => row.classList.toggle('active', position === index));
      const row = index >= 0 ? list.children[index] : null;
      if (row) {
        input.setAttribute('aria-activedescendant', row.id);
        row.scrollIntoView?.({ block: 'nearest' });
      } else input.removeAttribute('aria-activedescendant');
    }

    function pick(item) {
      state.chosen = item;
      input.value = item ? item.name : '';
      close();
      onPick(item);
    }

    input.addEventListener('focus', () => { input.select?.(); open(''); });
    input.addEventListener('click', () => { if (list.hidden) open(''); });
    input.addEventListener('blur', () => close());
    input.addEventListener('input', () => {
      state.chosen = state.items.find(item => item.name.toLowerCase() === input.value.trim().toLowerCase()) || null;
      open(input.value);
      if (state.active < 0 && state.shown.length && input.value.trim()) highlight(0);
      onType(state.chosen);
    });
    input.addEventListener('keydown', event => {
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        if (list.hidden) { open(input.value); return; }
        const step = event.key === 'ArrowDown' ? 1 : -1;
        if (state.shown.length) highlight((state.active + step + state.shown.length) % state.shown.length);
      } else if (event.key === 'Enter') {
        if (!list.hidden && state.shown[state.active]) { event.preventDefault(); pick(state.shown[state.active]); }
      } else if (event.key === 'Escape' && !list.hidden) {
        event.preventDefault();
        event.stopPropagation();
        close();
      }
    });
    state.chosen = state.items.find(item => item.id === value) || null;
    input.value = state.chosen ? state.chosen.name : '';
    return { box, input, list, state, value: () => state.chosen, text: () => input.value };
  }

  // Function = Empty Form
  function emptyForm() {
    return { fields: {}, quantities: {}, levels: {}, infusions: {}, effects: {}, replace: {}, repair: {}, move: {}, remove: {}, add: [], panels: {}, garage: null, look: null, parking: {}, creatures: {}, copies: [], release: {}, found: {}, workshop: {} };
  }

  // Function = View State
  // Filters and choices of the lists.
  function viewState() {
    return { filter: '', category: ALL, sort: 'save', layout: '', list: false, selected: new Set(), last: '', shown: {}, scroll: {},
      addFilter: '', addCategory: '', addQuantity: 1, addCopies: 1, addStacks: 1, addRarity: 0, addLevel: 0, addInfusion: 0, addTo: 'bag', panel: '', panelFilter: '' };
  }

  // Function = Highest Level
  // A few infusions stop before the highest level of the item.
  function highestLevel(character, levelMax, infusion) {
    const limit = character.infusionLevels?.[Number(infusion) || 0];
    return limit === undefined || limit === null ? levelMax : Math.min(limit, levelMax ?? limit);
  }

  // Function = Current
  // An item with the changes of the form.
  function current(item, form) {
    const { ref } = item;
    const replaced = form.replace?.[ref];
    const now = { ...item, ...(replaced ? { name: replaced.name, category: replaced.category, icon: replaced.icon, picture: replaced.picture, levelMax: replaced.levelMax, infusions: replaced.infusions,
      level: replaced.levelMax ? replaced.level : undefined, infusion: replaced.infusable ? replaced.infusion : undefined, durability: undefined, effects: undefined, replaced: true } : {}) };
    if (!replaced && form.levels?.[ref] !== undefined) now.level = Number(form.levels[ref]);
    if (!replaced && form.infusions?.[ref] !== undefined) now.infusion = Number(form.infusions[ref]);
    if (form.quantities?.[ref] !== undefined) now.quantity = Number(form.quantities[ref]);
    if (form.repair?.[ref] && now.durability !== undefined) now.durability = Math.max(item.durability, item.durabilityMax);
    now.place = form.move?.[ref] || item.place || 'bag';
    now.moved = now.place !== (item.place || 'bag');
    now.removed = Boolean(form.remove?.[ref]);
    now.changed = Boolean(replaced) || now.moved || now.quantity !== item.quantity || now.level !== item.level || now.infusion !== item.infusion
      || now.durability !== item.durability || Boolean(form.effects?.[ref] && Object.entries(form.effects[ref]).some(([key, value]) => String(item.effects?.find(entry => entry.key === key)?.value) !== String(value)));
    return now;
  }

  // Function = Changes Of One Item
  const PARTS = ['quantities', 'levels', 'infusions', 'effects', 'replace', 'repair', 'move', 'remove'];
  function forget(form, ref, parts = PARTS) {
    for (const part of parts) if (form[part]) delete form[part][ref];
  }

  function setLevel(form, item, level) {
    if (form.replace[item.ref]) form.replace[item.ref].level = Number(level) || 0; else form.levels[item.ref] = level;
  }

  function setInfusion(character, form, item, infusion) {
    if (form.replace[item.ref]) form.replace[item.ref].infusion = Number(infusion); else form.infusions[item.ref] = Number(infusion);
    const now = current(item, form);
    if (now.level === undefined) return;
    const highest = highestLevel(character, now.levelMax, infusion);
    if (now.level > highest) setLevel(form, item, String(highest));
  }

  function setPlace(form, item, place) {
    if (item.movable && !form.remove[item.ref]) {
      if (place === (item.place || 'bag')) delete form.move[item.ref]; else form.move[item.ref] = place;
    }
  }

  // Function = Duplicate Stacks
  // Stacks of the same good in the same place: some games cut a stack that is
  // too big in many small ones, which fills the inventory.
  function duplicates(character, form) {
    const stacks = new Map();
    for (const item of character.inventory) {
      const now = current(item, form);
      if (!item.editable || !item.removable || item.gun || item.stack === false || now.removed || /^spells|sorceries|incantations$/i.test(now.category)) continue;
      // Two characters can share the list: each has an inventory of its own ("bag1:4").
      const owner = /^[a-z]+\d*:/.exec(String(item.ref))?.[0] || '';
      const key = `${owner}|${now.place}|${now.category}|${now.name}`;
      if (!stacks.has(key)) stacks.set(key, []);
      stacks.get(key).push(item);
    }
    return [...stacks.values()].filter(group => group.length > 1);
  }

  // Function = Merge Stacks
  // Dark Souls II cuts a stack above 99 in many (stackLimit): one stack of 99
  // is kept, or the next save of the game would fill the inventory again.
  function mergeStacks(character, form) {
    for (const group of duplicates(character, form)) {
      const total = group.reduce((sum, item) => sum + current(item, form).quantity, 0);
      const kept = group.reduce((best, item) => (item.max > best.max ? item : best));
      form.quantities[kept.ref] = String(Math.min(total, kept.max, character.stackLimit || kept.max));
      for (const item of group) if (item !== kept) { forget(form, item.ref); form.remove[item.ref] = true; }
    }
  }

  // More than 100000 rounds never run out.
  function shortNumber(value, gun = false) {
    if (gun && value >= 100000) return '∞';
    return value > 999999 ? `${Math.floor(value / 1000000)}M` : String(value);
  }

  function infusionName(character, item) {
    return item.infusion ? character.infusions?.[item.infusion] || '' : '';
  }

  // Function = Tile
  // An item, as a tile (or a line when the list is on).
  function tile(document, character, item, { selected = false, note = '' } = {}) {
    const node = el(document, 'button', 'se-item');
    node.type = 'button';
    node.style.setProperty('--se-hue', String(icons.hueOfItem(item)));
    if (item.ref !== undefined) node.dataset.ref = item.ref;
    node.setAttribute('aria-pressed', String(selected));
    const states = { 'se-selected': selected, 'se-removed': item.removed, 'se-changed': item.changed && !item.removed, 'se-worn': item.worn };
    for (const [name, on] of Object.entries(states)) node.classList.toggle(name, Boolean(on));
    const art = el(document, 'span', 'se-item-art');
    art.append(pictures.art(document, item));
    const infusion = infusionName(character, item);
    const about = [item.removed ? 'Removed' : item.moved ? (item.place === 'box' ? 'Stored' : 'Taken out') : item.replaced ? 'Replaced' : '', infusion, item.note, note].filter(Boolean).join(' · ');
    node.append(art, el(document, 'span', 'se-item-name', item.name));
    if (about) node.append(el(document, 'span', 'se-item-note', about));
    if (item.level) node.append(el(document, 'span', 'se-item-level', `+${item.level}`));
    const count = item.quantity > 1 ? shortNumber(item.quantity, item.gun) : '';
    if (count) node.append(el(document, 'span', 'se-item-count', count));
    // A picture is not covered by the numbers above it.
    node.classList.toggle('se-badged', Boolean(item.level || count));
    node.title = [item.name + (item.level ? ` +${item.level}` : ''), infusion, item.category, item.quantity > 1 ? `× ${item.quantity}` : '', item.note].filter(Boolean).join(' · ');
    return node;
  }

  // Function = Category Chips
  function chips(document, names, chosen, onChoose, label) {
    const box = el(document, 'div', 'se-cats');
    box.setAttribute('role', 'group');
    box.setAttribute('aria-label', label);
    // A wheel moves the row sideways.
    box.addEventListener('wheel', event => {
      if (event.deltaX || box.scrollWidth <= box.clientWidth) return;
      box.scrollLeft += event.deltaY;
      event.preventDefault();
    }, { passive: false });
    for (const [name, count, kind] of names) {
      const chip = button(document, name, () => onChoose(name), 'se-cat', kind);
      chip.dataset.category = name;
      chip.setAttribute('aria-pressed', String(name === chosen));
      if (count !== undefined && count !== '') chip.append(el(document, 'span', 'se-cat-count', String(count)));
      if (kind) chip.style.setProperty('--se-hue', String(icons.hueOf(kind)));
      box.append(chip);
    }
    return box;
  }

  function commonIcon(items) {
    const counts = new Map();
    for (const item of items) counts.set(icons.iconOf(item), (counts.get(icons.iconOf(item)) || 0) + 1);
    return [...counts].sort((left, right) => right[1] - left[1])[0]?.[0] || 'misc';
  }

  // Function = Items View
  function itemsView(document, ctx) {
    const { character, view } = ctx;
    const places = character.places?.length ? character.places : [{ id: 'bag', name: 'Inventory' }];
    const box = el(document, 'section', 'se-items-view');
    if (!character.inventory.length) {
      box.append(el(document, 'p', 'card-hint', 'Nothing to list for this character.'));
      return box;
    }
    if (places.length < 2) view.layout = 'bag';
    else if (!view.layout) view.layout = 'both';
    const tools = el(document, 'div', 'se-toolbar');
    const cats = el(document, 'div');
    const work = el(document, 'div', 'se-work');
    const inspector = el(document, 'aside', 'card se-inspector');
    inspector.setAttribute('aria-label', 'Selected items');
    let now = [];

    // ── Toolbar ──
    const search = el(document, 'input', 'se-search');
    search.type = 'search';
    search.placeholder = 'Search your items';
    search.value = view.filter;
    search.setAttribute('aria-label', 'Search your items');
    search.addEventListener('input', () => { view.filter = search.value; view.shown = {}; draw(); });
    tools.append(search);
    if (places.length > 1) {
      const layouts = [['bag', places[0].name, 'bag'], ['box', places[1].name, 'chest'], ['both', 'Side by side', '']];
      const switcher = el(document, 'div', 'se-switch');
      switcher.setAttribute('role', 'group');
      switcher.setAttribute('aria-label', 'What to show');
      for (const [id, name, kind] of layouts) {
        const option = button(document, name, () => { view.layout = id; for (const other of switcher.children) other.setAttribute('aria-pressed', String(other === option)); draw(); }, '', kind);
        option.dataset.layout = id;
        option.setAttribute('aria-pressed', String(view.layout === id));
        switcher.append(option);
      }
      tools.append(switcher);
    }
    const sort = select(document, SORTS, view.sort, 'Sort');
    sort.addEventListener('change', () => { view.sort = sort.value; draw(); });
    const lines = button(document, view.list ? 'Tiles' : 'List', () => { view.list = !view.list; lines.textContent = view.list ? 'Tiles' : 'List'; draw(); });
    lines.title = 'Show the items as tiles or as a list';
    tools.append(sort, lines);

    // ── Lists ──
    function listed(place) {
      const found = matching(now.filter(item => item.place === place && (view.category === ALL || item.category === view.category)), view.filter);
      const by = { name: (a, b) => a.name.localeCompare(b.name), category: (a, b) => a.category.localeCompare(b.category) || a.name.localeCompare(b.name),
        level: (a, b) => (b.level ?? -1) - (a.level ?? -1) || a.name.localeCompare(b.name), quantity: (a, b) => b.quantity - a.quantity }[view.sort];
      return by ? [...found].sort(by) : found;
    }

    function pane(place) {
      const found = listed(place.id);
      const node = el(document, 'section', 'card se-pane');
      node.dataset.place = place.id;
      const head = el(document, 'header', 'se-pane-head');
      const total = now.filter(item => item.place === place.id && !item.removed).length;
      const title = el(document, 'h4', '', place.name);
      head.append(icons.icon(document, place.id === 'box' ? 'chest' : 'bag'), title, el(document, 'span', 'se-pane-count', place.slots ? `${total} / ${place.slots}` : String(total)));
      const all = button(document, found.length ? `Select ${found.length}` : 'Select', () => {
        const refs = found.filter(item => !item.removed).map(item => item.ref);
        const every = refs.length && refs.every(ref => view.selected.has(ref));
        if (every) for (const ref of refs) view.selected.delete(ref); else for (const ref of refs) view.selected.add(ref);
        draw();
      }, 'se-small');
      all.dataset.action = 'select-all';
      all.disabled = !found.length;
      head.append(all);
      if (place.slots) {
        const gauge = el(document, 'span', 'se-gauge');
        gauge.style.setProperty('--se-part', String(Math.min(1, total / place.slots)));
        if (total / place.slots > 0.9) gauge.classList.add('se-full');
        head.append(gauge);
      }
      const frame = el(document, 'div', 'se-scroll se-pane-list');
      const grid = el(document, 'div', view.list ? 'se-items se-list' : 'se-items');
      frame.append(grid);
      node.append(head, frame);
      let shown = 0;
      const more = () => {
        const next = found.slice(shown, Math.max(view.shown[place.id] || 0, shown + STEP));
        shown += next.length;
        view.shown[place.id] = shown;
        grid.append(...next.map(item => tile(document, character, item, { selected: view.selected.has(item.ref) })));
      };
      more();
      if (!found.length) {
        const empty = el(document, 'p', 'se-empty');
        empty.append(icons.icon(document, place.id === 'box' ? 'chest' : 'bag'), el(document, 'span', '', view.filter || view.category !== ALL ? 'Nothing here with this search.'
          : place.id === 'box' ? 'The storage is empty. Drag items here, or select them and store them.' : 'Nothing here.'));
        frame.append(empty);
      }
      frame.addEventListener('scroll', () => {
        view.scroll[place.id] = frame.scrollTop;
        if (shown < found.length && frame.scrollTop + frame.clientHeight > frame.scrollHeight - 400) more();
      });
      grid.addEventListener('click', event => choose(event, found));
      grid.addEventListener('pointerdown', event => startDrag(event, place.id));
      return node;
    }

    function choose(event, found) {
      const ref = event.target.closest?.('.se-item')?.dataset.ref;
      if (!ref || dragged) return;
      const { selected } = view;
      if (event.shiftKey && view.last) {
        const places = [found.findIndex(item => item.ref === view.last), found.findIndex(item => item.ref === ref)].sort((a, b) => a - b);
        if (places[0] >= 0) for (const item of found.slice(places[0], places[1] + 1)) selected.add(item.ref); else selected.add(ref);
      } else if (event.ctrlKey || event.metaKey) {
        if (selected.has(ref)) selected.delete(ref); else selected.add(ref);
      } else {
        const alone = selected.size === 1 && selected.has(ref);
        selected.clear();
        if (!alone) selected.add(ref);
      }
      view.last = ref;
      mark();
    }

    // Only the look of the selection changes: the lists stay as they are.
    function mark() {
      for (const node of work.querySelectorAll('.se-item')) {
        const on = view.selected.has(node.dataset.ref);
        node.classList.toggle('se-selected', on);
        node.setAttribute('aria-pressed', String(on));
      }
      drawInspector();
    }

    // ── Drag from one place to the other ──
    // Done with the pointer: the window of the app keeps the drag and drop of
    // the browser for files.
    let dragged = false;
    function startDrag(event, from) {
      const source = event.target.closest?.('.se-item');
      if (!source || event.button || event.pointerType === 'touch' || view.layout !== 'both') return;
      const start = { x: event.clientX, y: event.clientY };
      let ghost = null;
      let over = null;
      const move = moveEvent => {
        if (!ghost) {
          if (Math.hypot(moveEvent.clientX - start.x, moveEvent.clientY - start.y) < 7) return;
          if (!view.selected.has(source.dataset.ref)) { view.selected.clear(); view.selected.add(source.dataset.ref); mark(); }
          const count = [...view.selected].filter(ref => now.find(item => item.ref === ref)?.place === from).length;
          ghost = el(document, 'div', 'se-ghost');
          ghost.style.setProperty('--se-hue', source.style.getPropertyValue('--se-hue'));
          ghost.append(source.querySelector('.se-item-art').cloneNode(true), el(document, 'span', '', count > 1 ? `${count} items` : source.querySelector('.se-item-name').textContent));
          document.body.append(ghost);
          dragged = true;
        }
        ghost.style.transform = `translate(${moveEvent.clientX + 12}px, ${moveEvent.clientY + 12}px)`;
        const target = document.elementFromPoint(moveEvent.clientX, moveEvent.clientY)?.closest('.se-pane');
        if (target !== over) { over?.classList.remove('se-drop'); over = target?.dataset.place !== from ? target : null; over?.classList.add('se-drop'); }
        moveEvent.preventDefault();
      };
      const end = () => {
        document.removeEventListener('pointermove', move);
        document.removeEventListener('pointerup', end);
        document.removeEventListener('pointercancel', end);
        ghost?.remove();
        const to = over?.dataset.place;
        over?.classList.remove('se-drop');
        if (to) moveTo(to);
        setTimeout(() => { dragged = false; }, 0); // after the click that follows
      };
      document.addEventListener('pointermove', move);
      document.addEventListener('pointerup', end);
      document.addEventListener('pointercancel', end);
    }

    // ── Changes ──
    const chosen = () => character.inventory.filter(item => view.selected.has(item.ref));
    const place = id => places.find(other => other.id === id)?.name || 'storage';
    const into = id => (place(id).includes("'s ") ? place(id) : `the ${place(id)}`);

    function moveTo(to) {
      const items = chosen().filter(item => item.movable);
      if (items.length) ctx.act(`Move ${items.length}`, form => { for (const item of items) setPlace(form, item, to); });
    }

    function replaceItem(item) {
      const group = (character.groups || []).find(names => names.includes(item.category)) || [item.category];
      const was = current(item, ctx.form);
      openCatalog(document, ctx, { title: `Replace ${was.name}`, categories: group, category: was.category, onPick: entry => {
        ctx.act(`Replace ${item.name}`, form => {
          forget(form, item.ref, ['levels', 'infusions', 'effects', 'repair', 'remove']);
          const infusion = entry.infusable && was.infusion && (!entry.infusions || entry.infusions.includes(was.infusion)) ? was.infusion : 0;
          form.replace[item.ref] = { id: entry.id, category: entry.category, name: entry.name, icon: entry.icon, picture: entry.picture, levelMax: entry.levelMax, infusable: Boolean(entry.infusable),
            infusions: entry.infusions, infusion, level: Math.min(was.level || 0, highestLevel(character, entry.levelMax || 0, infusion)) };
        });
      } }, box);
    }

    // ── Inspector ──
    function drawInspector() {
      const items = chosen();
      for (const ref of [...view.selected]) if (!items.some(item => item.ref === ref)) view.selected.delete(ref);
      inspector.replaceChildren(...(!items.length ? overview() : items.length === 1 ? details(items[0]) : several(items)));
    }

    function overview() {
      const nodes = [el(document, 'h4', '', 'Nothing selected'),
        el(document, 'p', 'card-hint', places.length > 1 ? 'Click an item to change it. Ctrl or Shift + click selects several. Drag them to the other side to store them or take them out.'
          : 'Click an item to change it. Ctrl or Shift + click selects several.')];
      const actions = el(document, 'div', 'se-side-actions');
      const extra = duplicates(character, ctx.form).reduce((sum, group) => sum + group.length - 1, 0);
      if (extra) {
        actions.append(el(document, 'p', 'se-tip', `${extra} slot${extra > 1 ? 's are' : ' is'} taken by stacks of the same item.${character.stackLimit ? ` One stack of ${character.stackLimit} is kept of each.` : ''}`),
          Object.assign(button(document, 'Join the stacks', () => ctx.act('Join the stacks', form => mergeStacks(character, form)), 'btn-primary', 'chest')));
      }
      const broken = now.filter(item => item.durabilityMax && item.durability < item.durabilityMax && !item.removed);
      if (broken.length) actions.append(button(document, `Repair everything (${broken.length})`, () => ctx.act('Repair everything', form => { for (const item of broken) form.repair[item.ref] = true; }), '', 'hammer'));
      const upgrades = now.filter(item => item.level !== undefined && !item.removed && item.level < highestLevel(character, item.levelMax, item.infusion));
      if (upgrades.length) actions.append(button(document, `Upgrade everything to the maximum (${upgrades.length})`, () => ctx.act('Upgrade everything', form => upgradeAll(form, upgrades)), '', 'ore'));
      const stats = el(document, 'dl', 'se-stats');
      const groups = new Map();
      for (const item of now) if (!item.removed) groups.set(item.category, (groups.get(item.category) || 0) + 1);
      for (const [name, count] of [...groups].sort((a, b) => b[1] - a[1]).slice(0, 6)) {
        const line = el(document, 'div');
        line.style.setProperty('--se-part', String(count / now.length));
        line.append(el(document, 'dt', '', name), el(document, 'dd', '', String(count)));
        stats.append(line);
      }
      return [...nodes, actions, stats];
    }

    function upgradeAll(form, items) {
      for (const item of items) setLevel(form, item, String(highestLevel(character, item.levelMax, current(item, form).infusion)));
    }

    function labelled(text, ...nodes) {
      const box = el(document, 'div', 'se-prop');
      box.append(el(document, 'span', 'se-field-label', text), ...nodes);
      return box;
    }

    function details(item) {
      const shown = current(item, ctx.form);
      const nodes = [];
      const head = el(document, 'header', 'se-inspect-head');
      const kind = icons.iconOf(shown);
      const art = el(document, 'span', 'se-item-art se-big');
      art.style.setProperty('--se-hue', String(icons.hueOfItem(shown)));
      art.append(pictures.art(document, shown));
      const title = el(document, 'div');
      title.append(el(document, 'h4', '', shown.name), el(document, 'span', 'se-muted', [shown.category, item.worn ? item.note || 'Worn' : '', place(shown.place)].filter(Boolean).join(' · ')));
      head.append(art, title);
      nodes.push(head);
      if (shown.replaced && item.effects) nodes.push(el(document, 'p', 'se-tip', 'Save, then select it again to choose its effects.'));
      else if (item.warning) nodes.push(el(document, 'p', 'se-tip', item.warning));
      if (!shown.removed) {
        if (item.editable) {
          const name = item.quantityLabel || 'Quantity';
          const shortcuts = item.gun ? [[endless(item) ? 'Infinite' : 'Max', Math.min(ENDLESS, item.max)]] : [['99', 99], ['999', 999], ['Max', item.max]].filter(([, value]) => value === item.max || Number(value) < item.max);
          nodes.push(labelled(name, stepper(document, { value: shown.quantity, min: item.gun ? 0 : 1, max: item.max, label: `${name} of ${shown.name}`, shortcuts,
            onChange: value => typed(item, `quantity ${item.ref}`, form => { form.quantities[item.ref] = value; }) })));
          if (item.stack === false && !item.gun && Number(shown.quantity) > 1) nodes.push(el(document, 'p', 'se-tip', 'The game gives one of this item at a time. More works in the save, but it is your own test.'));
          if (character.stackLimit) nodes.push(el(document, 'p', 'card-hint', `The game cuts a stack above ${character.stackLimit} in several ones, which fills the inventory.`));
        }
        if (shown.level !== undefined && shown.levelMax) {
          const highest = highestLevel(character, shown.levelMax, shown.infusion);
          const range = el(document, 'input', 'se-range');
          range.type = 'range'; range.min = '0'; range.max = String(highest); range.value = String(shown.level);
          range.setAttribute('aria-label', `Upgrade of ${shown.name}, slider`);
          const steps = stepper(document, { value: shown.level, max: highest, label: `Upgrade of ${shown.name}`, shortcuts: [['Max', highest]],
            onChange: value => { range.value = value; typed(item, `level ${item.ref}`, form => setLevel(form, item, value)); } });
          range.addEventListener('input', () => { steps.querySelector('input').value = range.value; typed(item, `level ${item.ref}`, form => setLevel(form, item, range.value)); });
          nodes.push(labelled('Upgrade', steps, range));
        }
        if (shown.infusion !== undefined && character.infusions?.length) {
          const names = character.infusions.map((name, index) => [index, name]).filter(([index]) => !shown.infusions || shown.infusions.includes(index));
          const label = character.infusionLabel || 'Infusion';
          const infusions = select(document, names, shown.infusion, `${label} of ${shown.name}`);
          infusions.disabled = names.length < 2;
          infusions.addEventListener('change', () => ctx.act(`${label} of ${shown.name}`, form => setInfusion(character, form, item, infusions.value)));
          nodes.push(labelled(label, infusions));
        }
        if (shown.durability !== undefined && shown.durabilityMax) {
          const bar = el(document, 'span', 'se-gauge se-durability');
          bar.style.setProperty('--se-part', String(Math.min(1, shown.durability / shown.durabilityMax)));
          const line = el(document, 'div', 'se-line');
          line.append(el(document, 'span', 'se-muted', `${shown.durability} / ${shown.durabilityMax}`));
          if (shown.durability < shown.durabilityMax) line.append(button(document, 'Repair', () => ctx.act(`Repair ${shown.name}`, form => { form.repair[item.ref] = true; }), 'se-small'));
          nodes.push(labelled('Durability', bar, line));
        }
        if (shown.effects?.length) nodes.push(effectsOf(item, shown));
      }
      const actions = el(document, 'div', 'se-side-actions');
      const add = (action, node) => { node.dataset.action = action; actions.append(node); };
      if (!shown.removed) {
        if (item.replaceable) add('replace', button(document, 'Replace with another item…', () => replaceItem(item), '', 'misc'));
        if (item.movable && places.length > 1) {
          const to = shown.place === 'box' ? 'bag' : 'box';
          add('move', button(document, to === 'box' ? `Put in ${into('box')}` : `Take out of ${into('box')}`, () => ctx.act(`Move ${shown.name}`, form => setPlace(form, item, to)), '', to === 'box' ? 'chest' : 'bag'));
        }
        if (character.canAdd?.length && item.replaceable) add('duplicate', button(document, 'Add another one', () => duplicate(item, shown), '', kind));
      }
      if (item.removable) add('remove', button(document, shown.removed ? 'Keep it' : 'Remove', () => ctx.act(`${shown.removed ? 'Keep' : 'Remove'} ${shown.name}`, form => {
        if (form.remove[item.ref]) delete form.remove[item.ref]; else { forget(form, item.ref); form.remove[item.ref] = true; }
      }), shown.removed ? '' : 'se-danger'));
      else if (item.worn) actions.append(el(document, 'p', 'card-hint', 'It is worn: take it off in the game to store it or remove it.'));
      if (shown.changed && !shown.removed) add('reset', button(document, 'Undo the changes of this item', () => ctx.act(`Reset ${item.name}`, form => forget(form, item.ref)), 'se-small'));
      if (!actions.childElementCount && nodes.length === 1) actions.append(el(document, 'p', 'card-hint', 'Nothing to change on this item.'));
      nodes.push(actions);
      return nodes;
    }

    // A second copy goes in the list of items to add.
    async function duplicate(item, shown) {
      const catalog = await ctx.loadCatalog();
      const entry = (catalog[shown.category] || []).find(other => other.name === shown.name);
      if (!entry) { ctx.say?.(`${shown.name} is not in the list of items: it cannot be added.`); return; }
      ctx.act(`Add ${shown.name}`, form => {
        const single = (character.separateCopies || []).includes(shown.category);
        const same = form.add.find(other => other.id === entry.id && other.level === (shown.level || undefined) && other.infusion === (shown.infusion || undefined));
        if (same && (single || (character.splits && same.quantity === shown.quantity))) same.copies = (same.copies || 1) + 1;
        else form.add.push({ id: entry.id, name: entry.name, category: shown.category, ...(entry.icon ? { icon: entry.icon } : {}), ...(entry.picture ? { picture: entry.picture } : {}), ...(single ? { copies: 1 } : { quantity: shown.quantity }),
          ...(shown.level ? { level: shown.level } : {}), ...(shown.infusion ? { infusion: shown.infusion } : {}), ...(character.addPlaces ? { to: shown.place === 'box' ? 'box' : character.addPlaces[0][0] } : shown.place === 'box' && !character.addTo && !character.addNote ? { to: 'box' } : {}) });
      });
    }

    function several(items) {
      const shown = items.map(item => current(item, ctx.form));
      const count = (test) => shown.filter(item => !item.removed && test(item));
      const nodes = [el(document, 'h4', '', `${items.length} items selected`)];
      const actions = el(document, 'div', 'se-side-actions');
      const add = (action, node) => { node.dataset.action = action; actions.append(node); };
      if (places.length > 1) {
        const [out, stored] = [count(item => item.movable && item.place === 'bag'), count(item => item.movable && item.place === 'box')];
        if (out.length) add('store', button(document, `Put ${out.length} in ${into('box')}`, () => ctx.act(`Store ${out.length}`, form => { for (const item of out) setPlace(form, items.find(other => other.ref === item.ref), 'box'); }), 'btn-primary', 'chest'));
        if (stored.length) add('take', button(document, `Take ${stored.length} out of ${into('box')}`, () => ctx.act(`Take out ${stored.length}`, form => { for (const item of stored) setPlace(form, items.find(other => other.ref === item.ref), 'bag'); }), out.length ? '' : 'btn-primary', 'bag'));
      }
      const guns = count(item => item.gun);
      const ammo = guns.every(endless) ? 'Infinite ammo' : 'Fill the magazines';
      if (guns.length) add('endless', button(document, `${ammo} (${guns.length})`, () => ctx.act(ammo, form => { for (const item of guns) form.quantities[item.ref] = String(Math.min(ENDLESS, item.max)); }), '', 'ammo'));
      // Keys and other single items only follow when nothing else is selected.
      const [loose, single] = [count(item => item.editable && !item.gun && item.stack !== false), count(item => item.editable && !item.gun)];
      const stacks = loose.length ? loose : single;
      if (stacks.length) {
        const input = numberInput(document, { value: 99, min: 1, max: Math.max(...stacks.map(item => item.max)), label: 'Quantity for the selected items' });
        const line = el(document, 'div', 'se-line');
        line.append(input, button(document, `Set the quantity (${stacks.length})`, () => ctx.act('Set the quantity', form => {
          for (const item of stacks) form.quantities[item.ref] = String(Math.max(1, Math.min(Number(input.value) || 1, item.max)));
        })));
        actions.append(line);
      }
      const upgrades = count(item => item.level !== undefined);
      if (upgrades.length) add('upgrade', button(document, `Highest upgrade (${upgrades.length})`, () => ctx.act('Highest upgrade', form => upgradeAll(form, upgrades.map(item => items.find(other => other.ref === item.ref)))), '', 'ore'));
      const infusable = count(item => item.infusion !== undefined && (!item.infusions || item.infusions.length > 1));
      if (infusable.length && character.infusions?.length) {
        const label = character.infusionLabel || 'Infusion';
        const line = el(document, 'div', 'se-line');
        const choice = select(document, character.infusions.map((name, index) => [index, name]), 0, `${label} for the selected items`);
        line.append(choice, button(document, `Set the ${label.toLowerCase()}`, () => ctx.act(`Set the ${label.toLowerCase()}`, form => {
          for (const item of infusable) if (!item.infusions || item.infusions.includes(Number(choice.value))) setInfusion(character, form, items.find(other => other.ref === item.ref), choice.value);
        })));
        actions.append(line);
      }
      const broken = count(item => item.durabilityMax && item.durability < item.durabilityMax);
      if (broken.length) add('repair', button(document, `Repair (${broken.length})`, () => ctx.act('Repair', form => { for (const item of broken) form.repair[item.ref] = true; }), '', 'hammer'));
      const removable = count(item => item.removable);
      if (removable.length) add('remove', button(document, `Remove (${removable.length})`, () => ctx.act(`Remove ${removable.length}`, form => { for (const item of removable) { forget(form, item.ref); form.remove[item.ref] = true; } }), 'se-danger'));
      const removed = shown.filter(item => item.removed);
      if (removed.length) add('keep', button(document, `Keep the ${removed.length} removed`, () => ctx.act('Keep', form => { for (const item of removed) delete form.remove[item.ref]; })));
      add('none', button(document, 'Clear the selection', () => { view.selected.clear(); mark(); }, 'se-small'));
      nodes.push(actions);
      return nodes;
    }

    // A list can have 14,000 effects (Bloodborne): it is sorted once for each save.
    function choicesOf(entry, pool, nameOf) {
      const sorted = ctx.data.effectChoices ||= {};
      const all = sorted[entry.pool] ||= pool.map(id => ({ id, name: nameOf(id, entry.pool) })).sort((left, right) => left.name.localeCompare(right.name));
      return entry.optional ? (sorted[`${entry.pool} or none`] ||= [{ id: 0xFFFFFFFF, name: 'None' }, ...all]) : all;
    }

    // The effects of an item, chosen among the ones the game allows: relics of
    // Nightreign, gems and runes of Bloodborne, enchantments of God of War.
    function effectsOf(item, shown) {
      const holder = el(document, 'div', 'se-effects');
      const value = entry => ctx.form.effects[item.ref]?.[entry.key] ?? entry.value;
      const nameOf = (id, pool) => ctx.data.effectNames?.[`${pool}:${id}`] || ctx.data.effectNames?.[String(id)] || 'None';
      for (const entry of shown.effects) {
        const label = el(document, entry.number ? 'div' : 'label', 'se-effect');
        label.append(el(document, 'span', 'se-field-label', entry.label));
        if (entry.number) {
          // The strength of an enchantment, not an effect to pick.
          const steps = stepper(document, { value: value(entry), min: entry.min, max: entry.max, label: `${entry.label} of ${item.name}`,
            onChange: next => typed(item, `${entry.key} of ${item.ref}`, form => { (form.effects[item.ref] ||= {})[entry.key] = Number(next); }) });
          steps.querySelector('input').name = entry.key;
          label.append(steps);
          holder.append(label);
          continue;
        }
        const pool = ctx.data.effectPools?.[entry.pool] || [];
        if (pool.length < 2 && !entry.free) label.append(el(document, 'span', 'se-effect-fixed', nameOf(value(entry), entry.pool)));
        else {
          label.append(createPicker(document, { items: choicesOf(entry, pool, nameOf), value: value(entry), placeholder: 'Search an effect', label: `${entry.label} of ${item.name}`,
            onPick: picked => ctx.act(`${entry.label} of ${item.name}`, form => { (form.effects[item.ref] ||= {})[entry.key] = picked.id; }) }).box);
        }
        holder.append(label);
      }
      return holder;
    }

    // While a number is typed, only the tile of the item is drawn again.
    function typed(item, name, change) {
      ctx.typed(name, change);
      now = character.inventory.map(other => current(other, ctx.form));
      const old = [...work.querySelectorAll('.se-item')].find(node => node.dataset.ref === item.ref);
      old?.replaceWith(tile(document, character, current(item, ctx.form), { selected: view.selected.has(item.ref) }));
    }

    function draw() {
      now = character.inventory.map(item => current(item, ctx.form));
      const names = [...new Set(now.map(item => item.category))];
      if (view.category !== ALL && !names.includes(view.category)) view.category = ALL;
      const position = cats.firstChild?.scrollLeft || 0;
      cats.replaceChildren(chips(document, [[ALL, now.length, ''], ...names.map(name => {
        const items = now.filter(item => item.category === name);
        return [name, items.length, commonIcon(items)];
      })], view.category, name => { view.category = name; view.shown = {}; draw(); }, 'Categories'));
      cats.firstChild.scrollLeft = position;
      const scroll = { ...view.scroll };
      work.dataset.layout = view.layout;
      work.replaceChildren(...places.filter(other => view.layout === 'both' || view.layout === other.id).map(pane), inspector);
      for (const node of work.querySelectorAll('.se-pane')) node.querySelector('.se-pane-list').scrollTop = scroll[node.dataset.place] || 0;
      drawInspector();
    }

    work.addEventListener('keydown', event => {
      const tiles = [...(event.target.closest?.('.se-items')?.querySelectorAll('.se-item') || [])];
      const at = tiles.indexOf(event.target);
      if (at < 0) return;
      if (event.key === 'Delete') {
        const items = chosen().filter(item => item.removable && !ctx.form.remove[item.ref]);
        if (items.length) ctx.act(`Remove ${items.length}`, form => { for (const item of items) { forget(form, item.ref); form.remove[item.ref] = true; } });
        event.preventDefault();
        return;
      }
      const columns = tiles.filter(node => node.offsetTop === tiles[0].offsetTop).length || 1;
      const step = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: columns, ArrowUp: -columns }[event.key];
      if (step && tiles[at + step]) { event.preventDefault(); tiles[at + step].focus(); }
    });
    box.append(tools, cats, work);
    draw();
    return Object.assign(box, { redraw: draw });
  }

  // Function = Catalogue
  // Every item of the game: tiles with a search and categories.
  function catalogue(document, { character, view, categories, category, onPick, owned = new Map(), onListed = (..._: any[]) => {} }) {
    const box = el(document, 'div', 'se-catalogue');
    const search = el(document, 'input', 'se-search');
    const cats = el(document, 'div');
    const frame = el(document, 'div', 'se-scroll se-catalogue-list');
    const grid = el(document, 'div', 'se-items');
    const state = { catalog: null, category, found: [], shown: 0 };
    search.type = 'search';
    search.placeholder = 'Loading the list…';
    search.value = view.addFilter || '';
    search.setAttribute('aria-label', 'Search in every item');
    frame.append(grid);
    // Some games give a rarity to their weapons and armors: one at a time can be shown.
    const rarities = el(document, 'div', 'se-rarities');
    box.append(search, cats, rarities, frame);

    const names = () => categories.filter(name => state.catalog[name]?.length);
    const entries = () => (state.category === ALL ? names() : [state.category]).flatMap(name => (state.catalog[name] || []).map(entry => ({ ...entry, category: name })));

    function more() {
      const next = state.found.slice(state.shown, state.shown + STEP);
      state.shown += next.length;
      grid.append(...next.map(entry => {
        // A finish or a part has one entry for each gun, named in its note.
        const held = owned.get(`${entry.category}|${entry.name}${String(entry.id).includes('@') ? `|${entry.note}` : ''}`);
        const node = tile(document, character, entry, { note: [held ? `You have ${shortNumber(held)}` : '', entry.rarity && !view.addRarity ? `Rarity ${entry.rarity}` : ''].filter(Boolean).join(' · ') });
        node.removeAttribute('aria-pressed');
        node.addEventListener('click', () => onPick(entry));
        return node;
      }));
    }

    function draw() {
      cats.replaceChildren(chips(document, [...(names().length > 1 ? [[ALL, undefined, '']] : []), ...names().map(name => [name, state.catalog[name].length, commonIcon(state.catalog[name].slice(0, 400).map(entry => ({ ...entry, category: name })))])],
        state.category, name => { state.category = name; draw(); }, 'Categories to choose from'));
      const every = entries();
      const known = [...new Set(every.map(entry => entry.rarity).filter(Boolean))].sort((left: any, right: any) => right - left);
      if (!known.includes(view.addRarity)) view.addRarity = 0;
      rarities.hidden = known.length < 2;
      rarities.replaceChildren(...(known.length < 2 ? [] : [chips(document, [['Any rarity', undefined, ''], ...known.map(rarity => [`Rarity ${rarity}`, every.filter(entry => entry.rarity === rarity).length, ''])],
        view.addRarity ? `Rarity ${view.addRarity}` : 'Any rarity', name => { view.addRarity = Number(name.replace('Rarity ', '')) || 0; draw(); }, 'Rarities to choose from')]));
      const all = view.addRarity ? every.filter(entry => entry.rarity === view.addRarity) : every;
      // A search that finds nothing here looks in the other categories too.
      state.found = matching(all, search.value);
      search.placeholder = `Search in ${all.length} items`;
      state.shown = 0;
      grid.replaceChildren();
      more();
      if (!state.found.length) grid.append(el(document, 'p', 'se-empty', state.category === ALL || categories.length < 2 ? 'No item with this name.' : 'No item with this name here: look in All.'));
      frame.scrollTop = 0;
      onListed(state.found, Boolean(search.value.trim()), state.category, view.addRarity);
    }
    search.addEventListener('input', () => { view.addFilter = search.value; draw(); });
    frame.addEventListener('scroll', () => { if (state.shown < state.found.length && frame.scrollTop + frame.clientHeight > frame.scrollHeight - 400) more(); });
    return Object.assign(box, { async load(loadCatalog) {
      state.catalog = await loadCatalog();
      if (state.category !== ALL && !names().includes(state.category)) state.category = names()[0] || ALL;
      draw();
    }, search, state });
  }

  // Function = Open Catalogue
  // The catalogue in a window, to choose one item.
  function openCatalog(document, ctx, { title, categories, category, onPick }, parent) {
    const dialog = el(document, 'dialog', 'se-dialog');
    const close = () => { dialog.close?.(); dialog.remove(); };
    const head = el(document, 'header', 'se-dialog-head');
    const list = catalogue(document, { character: ctx.character, view: { addFilter: '' }, categories, category, onPick: entry => { close(); onPick(entry); } });
    head.append(el(document, 'h4', '', title), Object.assign(button(document, '×', close, 'se-close'), { title: 'Close' }));
    head.lastChild.setAttribute('aria-label', 'Close');
    dialog.setAttribute('aria-label', title);
    dialog.append(head, list);
    dialog.addEventListener('cancel', event => { event.preventDefault(); close(); });
    dialog.addEventListener('click', event => { if (event.target === dialog) close(); });
    parent.append(dialog);
    dialog.showModal?.();
    void list.load(ctx.loadCatalog).then(() => list.search.focus());
    return dialog;
  }

  // Function = Add View
  // The catalogue on the left, what will be added on the right.
  function addView(document, ctx) {
    const { character, view } = ctx;
    const box = el(document, 'section', 'se-add-view');
    if (!character.canAdd?.length) {
      box.append(el(document, 'p', 'card-hint', 'Adding items is not available for this character.'));
      return box;
    }
    const places = character.places || [];
    const side = el(document, 'aside', 'card se-inspector se-cart');
    side.setAttribute('aria-label', 'Items to add');
    const single = name => (character.separateCopies || []).includes(name);
    const owned = new Map();
    for (const item of character.inventory) for (const key of [`${item.category}|${item.name}`, `${item.category}|${item.name}|${item.note}`]) owned.set(key, (owned.get(key) || 0) + (item.gun ? 1 : item.quantity || 1));
    let listed = { found: [], searched: false, category: '', rarity: 0 };

    // What the options say for one entry: only what applies to it.
    function wanted(entry) {
      const item: any = { id: entry.id, name: entry.name, category: entry.category };
      if (entry.icon) item.icon = entry.icon;
      if (single(entry.category)) item.copies = Math.max(1, Number(view.addCopies) || 1); else item.quantity = Math.max(1, Number(view.addQuantity) || 1);
      // Several stacks of the same thing, where the game keeps them apart.
      if (character.splits && !single(entry.category) && Number(view.addStacks) > 1) item.copies = Math.min(99, Number(view.addStacks));
      if (entry.infusable && Number(view.addInfusion) && (!entry.infusions || entry.infusions.includes(Number(view.addInfusion)))) item.infusion = Number(view.addInfusion);
      if (entry.levelMax) item.level = Math.min(Number(view.addLevel) || 0, highestLevel(character, entry.levelMax, item.infusion));
      // A game can take new items in more places than the two it shows.
      if (character.addPlaces) item.to = (character.addPlaces.find(([id]) => id === view.addTo) || character.addPlaces[0])[0];
      else if (view.addTo === 'box' && places.length > 1 && !character.addNote && !character.addTo) item.to = 'box';
      return item;
    }

    function add(entries) {
      ctx.act(entries.length > 1 ? `Add ${entries.length} items` : `Add ${entries[0].name}`, form => {
        for (const entry of entries) {
          const item = wanted(entry);
          const same = form.add.find(other => other.id === item.id && other.category === item.category && other.level === item.level && other.infusion === item.infusion && other.to === item.to);
          if (!same) form.add.push(item);
          else if (entries.length > 1) Object.assign(same, item);
          else if (item.quantity === undefined) same.copies += item.copies;
          // Where stacks stay apart, a second click is a second stack.
          else if (character.splits && same.quantity === item.quantity) same.copies = (same.copies || 1) + (item.copies || 1);
          else if (character.splits) form.add.push(item);
          else same.quantity += item.quantity;
        }
      });
    }

    const list = catalogue(document, { character, view, categories: character.canAdd, category: view.addCategory || character.canAdd[0], owned, onPick: entry => add([entry]),
      onListed: (found, searched, category, rarity) => { listed = { found, searched, category, rarity }; view.addCategory = category; drawOptions(); } });

    const options = el(document, 'div', 'se-options');
    function drawOptions() {
      const { found } = listed;
      const some = key => found.some(entry => entry[key]);
      const nodes = [];
      const field = (key, text, settings) => {
        const label = el(document, 'label', 'se-inline');
        const input = numberInput(document, { value: view[key], ...settings, label: text });
        input.addEventListener('input', () => { view[key] = input.value; });
        label.append(el(document, 'span', 'se-field-label', text), input);
        nodes.push(label);
      };
      const choice = (key, text, names) => {
        const label = el(document, 'label', 'se-inline');
        const input = select(document, names, view[key], text);
        input.addEventListener('change', () => { view[key] = input.value; });
        label.append(el(document, 'span', 'se-field-label', text), input);
        nodes.push(label);
      };
      if (found.some(entry => !single(entry.category))) field('addQuantity', 'Quantity', { min: 1, max: 999999999 });
      if (character.splits && found.some(entry => !single(entry.category))) field('addStacks', 'Stacks', { min: 1, max: 99 });
      if (found.some(entry => single(entry.category))) field('addCopies', 'Copies', { min: 1, max: 99 });
      if (some('levelMax')) field('addLevel', 'Upgrade', { min: 0, max: Math.max(...found.map(entry => entry.levelMax || 0)) });
      if (some('infusable') && character.infusions?.length) choice('addInfusion', character.infusionLabel || 'Infusion', character.infusions.map((name, index) => [index, name]));
      if (character.addPlaces) choice('addTo', 'Where', character.addPlaces);
      else if (places.length > 1 && !character.addTo && !character.addNote) choice('addTo', 'Where', places.map(other => [other.id, other.name]));
      const all = button(document, listed.searched ? `Add the ${found.length} found` : `Add all of ${listed.category === ALL ? 'the game' : listed.category}${listed.rarity ? `, rarity ${listed.rarity}` : ''} (${found.length})`, () => add(found));
      all.dataset.action = 'add-all';
      all.disabled = !found.length;
      nodes.push(all);
      options.replaceChildren(...nodes);
    }

    // Some games only take new items in one place.
    const note = () => {
      const text = character.addNote || (character.addTo && `New items go in the ${places.find(other => other.id === character.addTo)?.name.toLowerCase() || 'storage'}.`);
      return text ? [el(document, 'p', 'se-tip', text)] : [];
    };

    function drawCart() {
      const items = ctx.form.add;
      const head = el(document, 'header', 'se-line');
      head.append(el(document, 'h4', '', items.length ? `${items.length} to add` : 'Nothing to add yet'));
      if (items.length) head.append(button(document, 'Clear', () => ctx.act('Clear the list', form => { form.add.length = 0; }), 'se-small'));
      if (!items.length) {
        side.replaceChildren(head, el(document, 'p', 'card-hint', 'Choose the quantity and the upgrade above, then click an item: it is added when you save.'), ...note());
        return;
      }
      const rows = el(document, 'ul', 'se-scroll se-cart-list');
      for (const item of items.slice(0, LIST_LIMIT)) {
        const row = el(document, 'li', 'se-cart-item');
        const art = el(document, 'span', 'se-item-art');
        art.style.setProperty('--se-hue', String(icons.hueOfItem(item)));
        art.append(pictures.art(document, item));
        const text = el(document, 'span', 'se-cart-name');
        text.append(el(document, 'span', '', `${item.name}${item.level ? ` +${item.level}` : ''}`));
        const about = [infusionName(character, item), character.addPlaces?.find(([id]) => id === item.to)?.[1] || (item.to === 'box' ? places[1].name : '')].filter(Boolean).join(' · ');
        if (about) text.append(el(document, 'span', 'se-item-note', about));
        const key = item.quantity === undefined ? 'copies' : 'quantity';
        const input = numberInput(document, { value: item[key], min: 1, max: key === 'copies' ? 999 : 999999999, label: `${key === 'copies' ? 'Copies' : 'Quantity'} of ${item.name}` });
        input.addEventListener('input', () => ctx.typed(`add ${item.name}`, form => { form.add[items.indexOf(item)][key] = Math.max(1, Number(input.value) || 1); }));
        const remove = button(document, '×', () => ctx.act(`Take off ${item.name}`, form => { form.add.splice(items.indexOf(item), 1); }), 'se-close');
        remove.setAttribute('aria-label', `Take ${item.name} off the list`);
        row.append(art, text, input, remove);
        if (character.splits && key === 'quantity') {
          const stacks = numberInput(document, { value: item.copies || 1, min: 1, max: 99, label: `Stacks of ${item.name}` });
          stacks.addEventListener('input', () => ctx.typed(`stacks of ${item.name}`, form => { form.add[items.indexOf(item)].copies = Math.max(1, Math.min(99, Number(stacks.value) || 1)); }));
          remove.before(el(document, 'span', 'se-muted', '×'), Object.assign(stacks, { title: 'How many stacks' }));
        }
        rows.append(row);
      }
      if (items.length > LIST_LIMIT) rows.append(el(document, 'li', 'se-muted', `and ${items.length - LIST_LIMIT} more`));
      side.replaceChildren(head, ...note(), rows);
    }

    const main = el(document, 'div', 'card se-add-main');
    main.append(options, list);
    box.append(main, side);
    drawCart();
    void list.load(ctx.loadCatalog);
    return Object.assign(box, { redraw: drawCart });
  }

  return { hours, chips, timeInput, applyPreset, takeBack, pieces, isApplied, createPicker, matching, emptyForm, viewState, highestLevel, current, duplicates, mergeStacks, itemsView, addView, openCatalog, tile, stepper, numberInput, select, button, el, forget, infusionName, ALL };
});
