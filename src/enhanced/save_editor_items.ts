// GarlicTransfer Enhanced 0.6.0: the parts of the Save Editor page that list
// things: the item picker, the inventory, "Add items" and the extra panels
// (bonfires, ring effects, bosses...).
//
// Every part changes the `form` it is given and nothing else; the page turns
// the form into changes (save_editor_page.js, collectChanges).
(function expose(root, build) {
  const api = build();
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorItems = api;
})(typeof window !== 'undefined' ? window : null, function () {
  const LIST_LIMIT = 200;
  const ROW_LIMIT = 150;
  const ALL = 'All categories';

  // Function = Element
  function el(document, tag, className?, text?) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  // Function = Button
  function button(document, text, onClick, className = '') {
    const node = el(document, 'button', className, text);
    node.type = 'button';
    node.addEventListener('click', onClick);
    return node;
  }

  // Function = Number Input
  function numberInput(document, { value, min = 0, max, step = 1, label = '' }) {
    // 999999999 needs more room than 99.
    const input = el(document, 'input', max > 9999 ? 'se-qty se-wide' : 'se-qty');
    input.type = 'number';
    input.min = String(min);
    if (max !== undefined) input.max = String(max);
    input.step = String(step);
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

  // Function = Matching
  // Every word typed must be in the name, in any order.
  function matching(items, text) {
    const words = String(text || '').trim().toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return items;
    return items.filter(item => {
      const name = `${item.name || item.label} ${item.group || ''}`.toLowerCase();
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
    function show(chosen) {
      state.chosen = state.items.find(item => item.id === chosen) || null;
      input.value = state.chosen ? state.chosen.name : '';
    }
    show(value);
    return { box, input, list, state,
      setItems(next) { state.items = next; state.chosen = null; input.value = ''; close(); },
      value: () => state.chosen, text: () => input.value };
  }

  // Function = Empty Form
  function emptyForm() {
    return { fields: {}, quantities: {}, levels: {}, infusions: {}, effects: {}, remove: {}, add: [], panels: {} };
  }

  // Function = Highest Level
  // A few infusions stop at a lower level (Dark Souls I).
  function highestLevel(character, levelMax, infusion) {
    const limit = character.infusionLevels?.[Number(infusion) || 0];
    return limit === undefined ? levelMax : limit;
  }

  // Function = Inventory
  function inventoryView(document, { character, data, form, view }) {
    const box = el(document, 'section', 'card se-inventory');
    const items = character.inventory;
    box.append(el(document, 'h4', '', `Inventory (${items.length})`));
    if (!items.length) {
      box.append(el(document, 'p', 'card-hint', 'Nothing to list for this character.'));
      return box;
    }
    const has = key => items.some(item => item[key] !== undefined);
    const withLevels = has('level');
    const withInfusions = has('infusion') && character.infusions?.length;
    const search = el(document, 'input', 'se-filter');
    search.type = 'search';
    search.placeholder = 'Filter items';
    search.value = view.filter;
    search.setAttribute('aria-label', 'Filter items');
    const names = [...new Set(items.map(item => item.category))];
    if (view.category !== ALL && !names.includes(view.category)) view.category = ALL;
    const category = select(document, [ALL, ...names].map(name => [name, name]), view.category, 'Category');
    const tools = el(document, 'div', 'se-tools');
    tools.append(search, category);
    const table = el(document, 'table', 'se-table');
    const head = el(document, 'thead');
    const row = el(document, 'tr');
    const columns = ['Item', 'Category', ...(withLevels ? ['Upgrade'] : []),
      ...(withInfusions ? [character.infusionLabel || 'Infusion'] : []), 'Quantity', ''];
    for (const title of columns) row.append(el(document, 'th', '', title));
    head.append(row);
    const body = el(document, 'tbody');
    table.append(head, body);
    const frame = el(document, 'div', 'se-scroll');
    frame.append(table);
    const bulk = el(document, 'div', 'se-tools se-bulk');
    let all = false;

    function listed() {
      return matching(items, view.filter).filter(item => view.category === ALL || item.category === view.category);
    }

    function itemRow(item) {
      const line = el(document, 'tr');
      const removed = Boolean(form.remove[item.ref]);
      line.classList.toggle('se-removed', removed);
      const name = el(document, 'td');
      name.append(el(document, 'span', 'se-item-name', item.name));
      const about = [item.where, item.note].filter(Boolean).join(' · ');
      if (about) name.append(el(document, 'span', 'se-item-note', about));
      if (item.effects) name.append(effectsOf(item));
      line.append(name, el(document, 'td', 'se-muted', item.category));
      let level = null;
      if (withLevels) {
        const cell = el(document, 'td');
        if (item.level !== undefined) {
          level = numberInput(document, { value: form.levels[item.ref] ?? item.level, max: item.levelMax, label: `Upgrade of ${item.name}` });
          level.disabled = removed;
          level.addEventListener('input', () => { form.levels[item.ref] = level.value; });
          cell.append(level);
        }
        line.append(cell);
      }
      if (withInfusions) {
        const cell = el(document, 'td');
        if (item.infusion !== undefined) {
          const infusion = select(document, character.infusions.map((text, index) => [index, text]), form.infusions[item.ref] ?? item.infusion,
            `${character.infusionLabel || 'Infusion'} of ${item.name}`);
          infusion.disabled = removed;
          infusion.addEventListener('change', () => {
            form.infusions[item.ref] = Number(infusion.value);
            if (!level) return;
            level.max = String(highestLevel(character, item.levelMax, infusion.value));
            if (Number(level.value) > Number(level.max)) {
              level.value = level.max;
              form.levels[item.ref] = level.value;
            }
          });
          cell.append(infusion);
        }
        line.append(cell);
      }
      const quantity = el(document, 'td');
      if (item.editable) {
        const input = numberInput(document, { value: form.quantities[item.ref] ?? item.quantity, min: 1, max: item.max, label: `Quantity of ${item.name}` });
        input.disabled = removed;
        input.addEventListener('input', () => { form.quantities[item.ref] = input.value; });
        quantity.append(input);
      } else quantity.textContent = String(item.quantity);
      const last = el(document, 'td');
      if (item.removable) {
        const remove = button(document, removed ? 'Keep' : 'Remove', () => {
          if (form.remove[item.ref]) delete form.remove[item.ref]; else form.remove[item.ref] = true;
          fill();
        }, 'se-small');
        remove.setAttribute('aria-label', `${removed ? 'Keep' : 'Remove'} ${item.name}`);
        last.append(remove);
      }
      line.append(quantity, last);
      return line;
    }

    // Relics of Nightreign: their effects, chosen among the ones the game allows.
    function effectsOf(item) {
      const holder = el(document, 'div', 'se-effects');
      const value = entry => form.effects[item.ref]?.[entry.key] ?? entry.value;
      const nameOf = id => data.effectNames?.[String(id)] || 'None';
      const lines = el(document, 'span', 'se-item-note', item.effects.filter(entry => data.effectNames?.[String(value(entry))])
        .map(entry => nameOf(value(entry))).join(' · '));
      holder.append(lines);
      if (!item.effects.some(entry => (data.effectPools?.[entry.pool] || []).length > 1)) return holder;
      const edit = button(document, 'Change the effects', () => {
        edit.remove();
        for (const entry of item.effects) {
          const label = el(document, 'label', 'se-effect');
          label.append(el(document, 'span', 'se-field-label', entry.label));
          const choices = (data.effectPools?.[entry.pool] || []).map(id => ({ id, name: nameOf(id) }))
            .sort((left, right) => left.name.localeCompare(right.name));
          if (entry.optional) choices.unshift({ id: 0xFFFFFFFF, name: 'None' });
          const picker = createPicker(document, { items: choices, value: value(entry), placeholder: 'Search an effect', label: `${entry.label} of ${item.name}`,
            onPick: chosen => { (form.effects[item.ref] ||= {})[entry.key] = chosen.id; } });
          label.append(picker.box);
          holder.append(label);
        }
      }, 'se-small');
      holder.append(edit);
      return holder;
    }

    function fill() {
      const found = listed();
      const shown = all ? found : found.slice(0, ROW_LIMIT);
      body.replaceChildren(...shown.map(itemRow));
      if (shown.length < found.length) {
        const more = el(document, 'tr');
        const cell = el(document, 'td');
        cell.colSpan = columns.length;
        cell.append(button(document, `Show the ${found.length - shown.length} others`, () => { all = true; fill(); }, 'se-small'));
        more.append(cell);
        body.append(more);
      }
      fillBulk(found);
    }

    // One value for everything the filter shows.
    function fillBulk(found) {
      const stacks = found.filter(item => item.editable && !form.remove[item.ref]);
      const upgrades = found.filter(item => item.level !== undefined && !form.remove[item.ref]);
      const removable = found.filter(item => item.removable && !form.remove[item.ref]);
      const parts = [el(document, 'span', 'se-muted', `For the ${found.length} listed:`)];
      if (stacks.length) {
        const input = numberInput(document, { value: view.bulkQuantity, min: 1, max: 999999999, label: 'Quantity for every listed item' });
        input.addEventListener('input', () => { view.bulkQuantity = input.value; });
        parts.push(input, button(document, `Set the quantity (${stacks.length})`, () => {
          for (const item of stacks) form.quantities[item.ref] = String(Math.min(Number(input.value) || 1, item.max));
          fill();
        }, 'se-small'));
      }
      if (upgrades.length) {
        parts.push(button(document, `Highest upgrade (${upgrades.length})`, () => {
          for (const item of upgrades) {
            form.levels[item.ref] = String(highestLevel(character, item.levelMax, form.infusions[item.ref] ?? item.infusion));
          }
          fill();
        }, 'se-small'));
      }
      if (removable.length && (view.filter.trim() || view.category !== ALL)) {
        parts.push(button(document, `Remove (${removable.length})`, () => {
          for (const item of removable) form.remove[item.ref] = true;
          fill();
        }, 'se-small'));
      }
      bulk.replaceChildren(...(parts.length > 1 ? parts : []));
    }

    search.addEventListener('input', () => { view.filter = search.value; all = false; fill(); });
    category.addEventListener('change', () => { view.category = category.value; all = false; fill(); });
    fill();
    box.append(tools, bulk, frame);
    return box;
  }

  // Function = Add Items
  function addView(document, { character, form, view, loadCatalog }) {
    const box = el(document, 'section', 'card se-add');
    box.append(el(document, 'h4', '', 'Add items'));
    if (!character.canAdd?.length) {
      box.append(el(document, 'p', 'card-hint', 'Adding items is not available for this character.'));
      return box;
    }
    if (!character.canAdd.includes(view.addCategory)) view.addCategory = character.canAdd[0];
    const row = el(document, 'div', 'se-add-row');
    const options = el(document, 'div', 'se-add-row');
    const pending = el(document, 'div', 'se-pending');
    const category = select(document, character.canAdd.map(name => [name, name]), view.addCategory, 'Category');
    const picker = createPicker(document, { label: 'Item name', placeholder: 'Loading the list…', onPick: refresh, onType: refresh });
    row.append(category, picker.box);
    box.append(row, options, pending);
    let entries = [];

    function labelled(text, input) {
      const label = el(document, 'label', 'se-inline');
      label.append(el(document, 'span', 'se-field-label', text), input);
      return label;
    }

    function separate() { return (character.separateCopies || []).includes(view.addCategory); }

    // What the options say for one entry: only what applies to it.
    function chosen(entry) {
      const item: any = { id: entry.id, name: entry.name, category: view.addCategory };
      if (separate()) item.copies = Math.max(1, Number(view.addCopies) || 1);
      else item.quantity = Math.max(1, Number(view.addQuantity) || 1);
      if (entry.infusable && Number(view.addInfusion)) item.infusion = Number(view.addInfusion);
      if (entry.levelMax) item.level = Math.min(Number(view.addLevel) || 0, highestLevel(character, entry.levelMax, item.infusion));
      return item;
    }

    function add(list) {
      for (const entry of list) {
        const item: any = chosen(entry);
        const same = form.add.findIndex(other => other.id === item.id && other.category === item.category
          && other.level === item.level && other.infusion === item.infusion);
        if (same >= 0) form.add[same] = item; else form.add.push(item);
      }
      fillPending();
    }

    function refresh() {
      const entry = picker.value();
      const found = matching(entries, entry ? '' : picker.text());
      const parts = [];
      const some = key => (entry ? [entry] : found).some(item => item[key]);
      const field = (key, text, settings) => {
        const input = numberInput(document, { value: view[key], ...settings, label: text });
        input.addEventListener('input', () => { view[key] = input.value; });
        parts.push(labelled(text, input));
      };
      if (separate()) field('addCopies', 'Copies', { min: 1, max: 99 });
      else field('addQuantity', 'Quantity', { min: 1, max: 999999999 });
      if (some('levelMax')) field('addLevel', 'Upgrade', { min: 0, max: entry ? entry.levelMax : Math.max(...found.map(item => item.levelMax || 0)) });
      if (some('infusable') && character.infusions?.length) {
        const infusion = select(document, character.infusions.map((text, index) => [index, text]), view.addInfusion, character.infusionLabel || 'Infusion');
        infusion.addEventListener('change', () => { view.addInfusion = infusion.value; });
        parts.push(labelled(character.infusionLabel || 'Infusion', infusion));
      }
      const one = button(document, 'Add to the list', () => {
        if (!picker.value()) { picker.input.focus(); return; }
        add([picker.value()]);
      }, 'btn-primary');
      one.dataset.action = 'add';
      one.disabled = !entry;
      const several = button(document, picker.text().trim() && !entry ? `Add the ${found.length} found` : `Add the whole category (${entries.length})`,
        () => add(picker.text().trim() && !picker.value() ? found : entries));
      several.dataset.action = 'add-all';
      several.disabled = !(entry ? entries : found).length;
      options.replaceChildren(...parts, one, several);
    }

    function fillPending() {
      if (!form.add.length) { pending.replaceChildren(); return; }
      const list = el(document, 'ul', 'se-chips');
      for (const item of form.add) {
        const about = [item.infusion ? character.infusions[item.infusion] : '', item.level ? `+${item.level}` : '',
          item.quantity ? `×${item.quantity}` : item.copies > 1 ? `×${item.copies}` : ''].filter(Boolean).join(' ');
        const chip = el(document, 'li', 'se-chip', `${item.name}${about ? ` ${about}` : ''}`);
        const remove = button(document, '×', () => { form.add.splice(form.add.indexOf(item), 1); fillPending(); }, 'se-chip-remove');
        remove.setAttribute('aria-label', `Take ${item.name} off the list`);
        chip.append(remove);
        list.append(chip);
      }
      const head = el(document, 'div', 'se-tools');
      head.append(el(document, 'span', 'se-muted', `${form.add.length} to add when you save:`),
        button(document, 'Clear the list', () => { form.add.length = 0; fillPending(); }, 'se-small'));
      pending.replaceChildren(head, list);
    }

    async function load() {
      const catalog = await loadCatalog();
      entries = catalog[view.addCategory] || [];
      picker.setItems(entries);
      picker.input.placeholder = `Search in ${entries.length} items`;
      refresh();
    }

    category.addEventListener('change', () => { view.addCategory = category.value; view.addInfusion = 0; void load(); });
    refresh();
    fillPending();
    void load();
    return box;
  }

  // Function = Panel
  // One group of extra values: ticks (bosses, graces) or numbers (bonfire
  // intensity, ring effects). Its content is made when it is opened.
  function panelView(document, { panel, form, view }) {
    const values = form.panels[panel.id] ||= {};
    const box = el(document, 'details', 'card se-panel');
    box.dataset.panel = panel.id;
    const summary = el(document, 'summary', 'se-panel-title');
    const count = el(document, 'span', 'se-muted');
    summary.append(el(document, 'h4', '', panel.title), count);
    if (panel.file) summary.append(el(document, 'code', 'se-panel-file', panel.file));
    box.append(summary);
    const toggles = panel.entries.every(entry => entry.toggle);
    const current = entry => values[entry.key] ?? entry.value;
    function counted() {
      count.textContent = toggles ? `${panel.entries.filter(entry => Number(current(entry))).length} / ${panel.entries.length}` : String(panel.entries.length);
    }
    counted();
    let filled = false;

    function entryView(entry) {
      if (entry.toggle) {
        const label = el(document, 'label', 'se-check');
        const input = el(document, 'input');
        input.type = 'checkbox';
        input.name = entry.key;
        input.checked = Boolean(Number(current(entry)));
        input.addEventListener('change', () => { values[entry.key] = input.checked ? 1 : 0; counted(); });
        label.append(input, el(document, 'span', '', entry.label));
        return label;
      }
      const label = el(document, 'label', 'se-field');
      const input = numberInput(document, { value: current(entry), min: entry.min, max: entry.max, step: entry.step });
      input.name = entry.key;
      input.addEventListener('input', () => { values[entry.key] = input.value; });
      label.append(el(document, 'span', 'se-field-label', entry.label), input);
      if (entry.note) label.append(el(document, 'span', 'se-field-note', entry.note));
      return label;
    }

    function content() {
      if (panel.note) box.append(el(document, 'p', 'card-hint', panel.note));
      const tools = el(document, 'div', 'se-tools');
      const search = el(document, 'input', 'se-filter');
      const body = el(document, 'div', 'se-scroll se-panel-body');
      let filter = '';
      search.type = 'search';
      search.placeholder = `Filter ${panel.title.toLowerCase()}`;
      search.setAttribute('aria-label', search.placeholder);
      const set = value => {
        for (const entry of matching(panel.entries, filter)) values[entry.key] = value;
        counted();
        fill();
      };
      const fill = () => {
        const groups = new Map();
        for (const entry of matching(panel.entries, filter)) {
          if (!groups.has(entry.group || '')) groups.set(entry.group || '', []);
          groups.get(entry.group || '').push(entry);
        }
        body.replaceChildren(...[...groups].flatMap(([group, entries]) => {
          const grid = el(document, 'div', toggles ? 'se-check-grid' : 'se-field-grid');
          grid.append(...entries.map(entryView));
          return group ? [el(document, 'h5', 'se-panel-group', group), grid] : [grid];
        }));
        if (!groups.size) body.append(el(document, 'p', 'card-hint', 'Nothing with this name.'));
      };
      search.addEventListener('input', () => { filter = search.value; fill(); });
      if (panel.entries.length > 8) tools.append(search);
      if (toggles && panel.entries.length > 1) {
        tools.append(button(document, 'Tick all listed', () => set(1), 'se-small'), button(document, 'Untick all listed', () => set(0), 'se-small'));
      } else if (!toggles && panel.entries.length > 1) {
        const first = panel.entries[0];
        const value = numberInput(document, { value: first.value, min: first.min, max: first.max, step: first.step, label: `Value for every listed line of ${panel.title}` });
        tools.append(value, button(document, 'Set all listed', () => set(value.value), 'se-small'));
      }
      fill();
      box.append(tools, body);
    }

    function toggle() {
      if (box.open) view.open.add(panel.id); else view.open.delete(panel.id);
      if (!box.open || filled) return;
      filled = true;
      content();
    }
    box.addEventListener('toggle', toggle);
    if (view.open.has(panel.id)) { box.open = true; toggle(); }
    return box;
  }

  return { createPicker, matching, emptyForm, highestLevel, inventoryView, addView, panelView, ALL };
});
