// GarlicTransfer Enhanced 0.6.0: the Save Editor page.
//
// Hub (games) → group (Dark Souls: I, II, III / Elden Ring: Elden Ring,
// Nightreign) → source (a Library save of this game, decrypted here, or a
// decrypted save already on the PC) → editor.
// The hub, the groups and the source step follow the app language; the editor
// itself stays in English, like the original editors (data-i18n-skip).
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorPage = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const t = (source, ...values) => {
    const translate = root?.GarlicI18n?.t;
    if (translate) return translate(source, ...values);
    return typeof source === 'string' ? source
      : source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '');
  };

  // Function = Element
  function el(document, tag, className, text) {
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

  // Function = Title Of
  function titleOf(titleId) { return String(titleId || '').toUpperCase().slice(0, 9); }

  // Function = Matching Saves
  // Library saves whose title is one of the editor's (CUSA for the PS4 game,
  // also played on PS5), and the ones of an unsupported PS5 version.
  function matchingSaves(saves, editor) {
    const wanted = new Set(editor.titleIds || []);
    const unsupported = new Set(editor.unsupportedTitleIds || []);
    return {
      usable: saves.filter(save => wanted.has(titleOf(save.titleId))),
      unsupported: saves.filter(save => unsupported.has(titleOf(save.titleId))),
    };
  }

  // Function = Changes
  // What the editor view changed, in the format of save-editors/run.py apply.
  function collectChanges(character, form) {
    const fields = {};
    for (const entry of character.fields) {
      if (!entry.editable || !(entry.key in form.fields)) continue;
      const value = form.fields[entry.key];
      if (String(value) !== String(entry.value)) fields[entry.key] = entry.key === 'Name' ? String(value) : Number(value);
    }
    const quantities = {};
    for (const item of character.inventory) {
      if (!item.editable || !(item.ref in form.quantities)) continue;
      const value = Number(form.quantities[item.ref]);
      if (value !== item.quantity) quantities[item.ref] = value;
    }
    const changes = { character: character.id };
    if (Object.keys(fields).length) changes.fields = fields;
    if (Object.keys(quantities).length) changes.quantities = quantities;
    if (form.add?.length) changes.add = form.add;
    return changes;
  }

  // Function = Has Changes
  function hasChanges(changes) {
    return Boolean(changes.fields || changes.quantities || changes.add);
  }

  // Function = Create Page
  function createPage({ document, api, actions, container, onBusy = () => {} }) {
    const state = { catalogue: null, view: 'hub', group: null, editor: null, target: '', fromLibrary: false,
      result: null, characterIndex: 0, form: null, catalog: null, filter: '' };

    function render() {
      container.replaceChildren(...view());
    }

    function view() {
      if (!state.catalogue) return [el(document, 'p', 'card-hint', t('Loading the editors…'))];
      if (state.view === 'group') return groupView();
      if (state.view === 'source') return sourceView();
      if (state.view === 'editor') return editorView();
      return hubView();
    }

    // ── Hub ──
    function hubView() {
      const grid = el(document, 'div', 'se-grid');
      for (const group of state.catalogue.groups) {
        const card = button(document, '', () => { state.group = group; state.view = 'group'; render(); }, 'se-tile');
        card.dataset.group = group.id;
        card.append(el(document, 'strong', 'se-tile-title', group.name),
          el(document, 'span', 'se-tile-detail', group.editors.map(editor => editor.short).join(' · ')));
        grid.append(card);
      }
      const nodes = [grid];
      for (const aside of state.catalogue.setAside || []) {
        const note = el(document, 'p', 'card-hint se-aside');
        note.textContent = t`${aside.name}: set aside for now (its editor has no license, so its code cannot be reused).`;
        nodes.push(note);
      }
      return nodes;
    }

    // ── Group ──
    function groupView() {
      const nodes = [back(() => { state.view = 'hub'; render(); }, t('All games'))];
      nodes.push(el(document, 'h3', 'se-heading', state.group.name));
      const grid = el(document, 'div', 'se-grid');
      for (const editor of state.group.editors) {
        const card = button(document, '', () => openSource(editor), 'se-tile');
        card.dataset.editor = editor.id;
        card.append(el(document, 'strong', 'se-tile-title', editor.short),
          el(document, 'span', 'se-tile-detail', editor.platforms.join(' · ')),
          el(document, 'span', 'se-tile-credit', t`Editor by ${editor.author} (${editor.license})`));
        grid.append(card);
      }
      nodes.push(grid);
      return nodes;
    }

    // ── Source ──
    async function openSource(editor) {
      state.editor = editor;
      state.view = 'source';
      state.saves = null;
      render();
      const saves = await actions.run('save-editor-library') || [];
      if (state.editor !== editor) return;
      state.saves = matchingSaves(saves, editor);
      render();
    }

    function sourceView() {
      const editor = state.editor;
      const nodes = [back(() => { state.view = 'group'; render(); }, state.group.name)];
      nodes.push(el(document, 'h3', 'se-heading', editor.name));
      const library = el(document, 'section', 'card se-source');
      library.append(el(document, 'h4', '', t('From your Library')));
      if (!state.saves) library.append(el(document, 'p', 'card-hint', t('Looking for this game in the Library…')));
      else if (!state.saves.usable.length) {
        library.append(el(document, 'p', 'card-hint', t`No save of this game in the Library. Download it from the PS5 first (title ${editor.titleIds.slice(0, 3).join(', ')}…).`));
      } else {
        const list = el(document, 'ul', 'se-saves');
        for (const save of state.saves.usable) {
          const item = el(document, 'li', 'se-save');
          const label = el(document, 'span', 'se-save-name', save.title || save.file);
          label.dataset.youtubePrivate = '';
          item.append(label, el(document, 'span', 'se-save-meta', `${titleOf(save.titleId)} · ${save.file}`),
            button(document, t('Decrypt and edit'), () => decryptAndEdit(save), 'btn-primary'));
          list.append(item);
        }
        library.append(list);
      }
      if (state.saves?.unsupported.length) {
        library.append(el(document, 'p', 'card-hint se-warning',
          t`${state.saves.unsupported.length} save(s) of the PS5 version (PPSA) are in the Library: this editor reads the PS4 version (CUSA) only.`));
      }
      const local = el(document, 'section', 'card se-source');
      local.append(el(document, 'h4', '', t('Already decrypted')),
        el(document, 'p', 'card-hint', editor.files === 'memory.dat'
          ? t('Choose the decrypted memory.dat of the game (PS4 save).')
          : t('Choose the decrypted save folder that holds the userdata files.')),
        button(document, t('Open a decrypted save…'), () => chooseLocal(), ''));
      const credit = el(document, 'p', 'card-hint se-credit');
      credit.append(t`Based on the editor of ${editor.author} (${editor.license}).`, ' ');
      const link = el(document, 'a', '', editor.upstream);
      link.href = '#';
      link.addEventListener('click', event => { event.preventDefault(); api.openLink?.(editor.upstream); });
      credit.append(link);
      nodes.push(library, local, credit);
      return nodes;
    }

    async function decryptAndEdit(save) {
      onBusy(true, t('Decrypting your save…'));
      await api.note(`[${state.editor.id}] decrypting ${titleOf(save.titleId)} ${save.file} from the Library`);
      try {
        const workspace = await actions.run('save-editor-decrypt', { key: save.key });
        if (!workspace) { onBusy(false, t('The save was not decrypted. See the Library for details.')); return; }
        const folder = await api.find(workspace);
        if (!folder) { onBusy(false, t('The decrypted save has no file this editor can read.')); return; }
        state.fromLibrary = true;
        await openEditor(folder);
      } finally { onBusy(false); }
    }

    async function chooseLocal() {
      const target = await api.choose({ file: state.editor.files === 'memory.dat' });
      if (!target) return;
      state.fromLibrary = false;
      const folder = (await api.find(target)) || target;
      onBusy(true, t('Opening the save…'));
      try { await openEditor(folder); } finally { onBusy(false); }
    }

    async function openEditor(target) {
      state.target = target;
      state.result = null;
      state.characterIndex = 0;
      state.message = '';
      try {
        state.data = await api.inspect({ editor: state.editor.id, target });
      } catch (error) {
        state.view = 'source';
        render();
        container.append(el(document, 'p', 'se-error', error.message));
        return;
      }
      state.catalog = null;
      resetForm();
      state.view = 'editor';
      render();
    }

    function resetForm() {
      state.form = { fields: {}, quantities: {}, add: [] };
    }

    // ── Editor (English, like the original editors) ──
    function editorView() {
      const data = state.data;
      const character = data.characters[state.characterIndex];
      const wrap = el(document, 'div', 'se-editor');
      wrap.dataset.i18nSkip = '';
      const head = el(document, 'div', 'se-editor-head');
      head.append(back(() => { state.view = 'source'; render(); }, 'Back'),
        el(document, 'strong', 'se-editor-title', state.editor.name));
      const select = el(document, 'select', 'se-character');
      select.setAttribute('aria-label', 'Character');
      data.characters.forEach((item, index) => {
        const option = el(document, 'option', '', `${item.slot ? `Slot ${item.slot}` : item.file} — ${item.name}`);
        option.value = String(index);
        option.dataset.youtubePrivate = '';
        select.append(option);
      });
      select.value = String(state.characterIndex);
      select.addEventListener('change', () => { state.characterIndex = Number(select.value); resetForm(); render(); });
      head.append(select);
      wrap.append(head);
      for (const warning of character.warnings || []) wrap.append(el(document, 'p', 'se-warning', warning));
      wrap.append(fieldsView(character));
      if (character.inventory.length || character.canAdd?.length) wrap.append(inventoryView(character), addView(character));
      else wrap.append(el(document, 'p', 'card-hint', 'This editor changes the values above only.'));
      const actionsRow = el(document, 'div', 'se-actions');
      const save = button(document, 'Save changes', () => saveChanges(character), 'btn-primary');
      save.dataset.action = 'save';
      actionsRow.append(save, button(document, 'Discard changes', () => { resetForm(); render(); }));
      wrap.append(actionsRow);
      if (state.message) wrap.append(el(document, 'p', state.messageError ? 'se-error' : 'se-done', state.message));
      if (state.result) wrap.append(resultView());
      return [wrap];
    }

    function fieldsView(character) {
      const box = el(document, 'section', 'card se-fields');
      const groups = new Map();
      for (const entry of character.fields) {
        if (!groups.has(entry.group)) groups.set(entry.group, []);
        groups.get(entry.group).push(entry);
      }
      for (const [group, entries] of groups) {
        box.append(el(document, 'h4', '', group));
        const grid = el(document, 'div', 'se-field-grid');
        for (const entry of entries) {
          const label = el(document, 'label', 'se-field');
          label.append(el(document, 'span', 'se-field-label', entry.label));
          const input = el(document, 'input');
          input.name = entry.key;
          if (entry.key === 'Name') {
            input.type = 'text'; input.maxLength = entry.max; input.dataset.youtubePrivate = '';
          } else {
            input.type = 'number'; input.min = String(entry.min); input.max = String(entry.max); input.step = '1';
          }
          input.value = entry.key in state.form.fields ? state.form.fields[entry.key] : entry.value;
          input.disabled = !entry.editable;
          input.addEventListener('input', () => { state.form.fields[entry.key] = input.value; });
          label.append(input);
          if (entry.note) label.append(el(document, 'span', 'se-field-note', entry.note));
          grid.append(label);
        }
        box.append(grid);
      }
      return box;
    }

    function inventoryView(character) {
      const box = el(document, 'section', 'card se-inventory');
      box.append(el(document, 'h4', '', `Inventory (${character.inventory.length})`));
      if (!character.inventory.length) {
        box.append(el(document, 'p', 'card-hint', 'Nothing to list for this character.'));
        return box;
      }
      const search = el(document, 'input', 'se-filter');
      search.type = 'search'; search.placeholder = 'Filter items'; search.value = state.filter;
      const table = el(document, 'table', 'se-table');
      const body = el(document, 'tbody');
      const head = el(document, 'thead');
      const headRow = el(document, 'tr');
      for (const title of ['Item', 'Category', 'Quantity']) headRow.append(el(document, 'th', '', title));
      head.append(headRow);
      table.append(head, body);
      function fill() {
        const wanted = state.filter.trim().toLowerCase();
        body.replaceChildren(...character.inventory
          .filter(item => !wanted || item.name.toLowerCase().includes(wanted) || item.category.toLowerCase().includes(wanted))
          .map(item => {
            const row = el(document, 'tr');
            row.append(el(document, 'td', '', item.name), el(document, 'td', 'se-muted', item.category));
            const cell = el(document, 'td');
            if (item.editable) {
              const input = el(document, 'input', 'se-qty');
              input.type = 'number'; input.min = '1'; input.max = String(item.max); input.step = '1';
              input.value = item.ref in state.form.quantities ? state.form.quantities[item.ref] : item.quantity;
              input.setAttribute('aria-label', `Quantity of ${item.name}`);
              input.addEventListener('input', () => { state.form.quantities[item.ref] = input.value; });
              cell.append(input);
            } else cell.textContent = String(item.quantity);
            row.append(cell);
            return row;
          }));
      }
      search.addEventListener('input', () => { state.filter = search.value; fill(); });
      fill();
      box.append(search, table);
      return box;
    }

    function addView(character) {
      const box = el(document, 'section', 'card se-add');
      box.append(el(document, 'h4', '', 'Add items'));
      if (!character.canAdd?.length) {
        box.append(el(document, 'p', 'card-hint', 'Adding items is not available in this editor yet.'));
        return box;
      }
      const row = el(document, 'div', 'se-add-row');
      const category = el(document, 'select');
      category.setAttribute('aria-label', 'Category');
      for (const name of character.canAdd) category.append(new document.defaultView.Option(name, name));
      const item = el(document, 'input');
      item.type = 'search'; item.placeholder = 'Item name';
      item.setAttribute('aria-label', 'Item name');
      const list = el(document, 'datalist');
      list.id = 'seItemList';
      item.setAttribute('list', list.id);
      const quantity = el(document, 'input', 'se-qty');
      quantity.type = 'number'; quantity.min = '1'; quantity.max = '999'; quantity.value = '1';
      quantity.setAttribute('aria-label', 'Quantity');
      async function options() {
        if (!state.catalog) state.catalog = await api.catalog({ editor: state.editor.id });
        list.replaceChildren(...(state.catalog[category.value] || []).map(entry => new document.defaultView.Option(entry.name)));
      }
      category.addEventListener('change', () => { void options(); });
      void options();
      const add = button(document, 'Add to the list', () => {
        const found = (state.catalog?.[category.value] || []).find(entry => entry.name === item.value);
        if (!found) { item.setCustomValidity('Choose an item from the list.'); item.reportValidity(); return; }
        item.setCustomValidity('');
        state.form.add.push({ id: found.id, name: found.name, category: category.value, quantity: Number(quantity.value) || 1 });
        render();
      });
      row.append(category, item, list, quantity, add);
      box.append(row);
      if (state.form.add.length) {
        const pending = el(document, 'ul', 'se-pending');
        for (const entry of state.form.add) pending.append(el(document, 'li', '', `${entry.name} ×${entry.quantity} (${entry.category})`));
        box.append(pending);
      }
      return box;
    }

    async function saveChanges(character) {
      const changes = collectChanges(character, state.form);
      if (!hasChanges(changes)) { state.message = 'Nothing to save: change a value first.'; state.messageError = true; render(); return; }
      onBusy(true, 'Saving…');
      try {
        const result = await api.apply({ editor: state.editor.id, target: state.target, changes });
        state.result = result;
        state.message = '';
        if (state.fromLibrary) await actions.run('save-editor-modified');
        const index = state.characterIndex;
        state.data = await api.inspect({ editor: state.editor.id, target: state.target });
        state.characterIndex = Math.min(index, state.data.characters.length - 1);
        resetForm();
      } catch (error) {
        state.message = error.message; state.messageError = true;
      } finally {
        onBusy(false);
        render();
      }
    }

    function resultView() {
      const box = el(document, 'section', 'card se-result');
      box.append(el(document, 'h4', '', 'Saved'));
      const list = el(document, 'ul');
      for (const change of state.result.changes) list.append(el(document, 'li', '', change));
      box.append(list, el(document, 'p', 'card-hint', `Written: ${state.result.written.join(', ')}. The files before this change are kept in the Save Editor backups.`));
      const row = el(document, 'div', 'se-actions');
      if (state.fromLibrary) {
        row.append(button(document, 'Encrypt it in the Library', () => { void actions.run('open-library', { refresh: false }); }, 'btn-primary'));
      }
      row.append(button(document, 'Open the backups folder', () => { void api.showBackups(); }));
      box.append(row);
      return box;
    }

    function back(onClick, label) {
      return button(document, `← ${label}`, onClick, 'link-button se-back');
    }

    async function load() {
      try { state.catalogue = await api.list(); } catch (error) {
        container.replaceChildren(el(document, 'p', 'se-error', error.message));
        return;
      }
      render();
    }

    return { load, render, state, openEditor, openSource };
  }

  return { createPage, collectChanges, hasChanges, matchingSaves };
});
