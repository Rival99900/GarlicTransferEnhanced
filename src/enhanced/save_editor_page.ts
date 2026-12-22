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

  // Function = Title Of
  function titleOf(titleId) { return String(titleId || '').toUpperCase().slice(0, 9); }

  // Function = Matching Saves
  // Library saves of the editor's game: by title ID (CUSA for the PS4 game,
  // PPSA for the PS5 one), or by name when not every ID is known.
  function matchingSaves(saves, editor) {
    const wanted = new Set(editor.titleIds || []);
    const name = String(editor.titleName || '').toLowerCase();
    return saves.filter(save => wanted.has(titleOf(save.titleId)) || (name && String(save.title || '').toLowerCase().includes(name)));
  }

  // Function = Changed Values
  // The values of the form that differ from the ones of the save.
  function changedValues(items, values, original) {
    const changed: any = {};
    for (const item of items) {
      if (!(item.ref in values) || original(item) === undefined) continue;
      const value = Number(values[item.ref]);
      if (Number.isFinite(value) && value !== original(item)) changed[item.ref] = value;
    }
    return changed;
  }

  // Function = Changes
  // What the editor view changed, in the format of save-editors/run.py apply.
  function collectChanges(character, form) {
    const fields: any = {};
    for (const entry of character.fields) {
      if (!entry.editable || !(entry.key in form.fields)) continue;
      const value = form.fields[entry.key];
      if (String(value) !== String(entry.value)) fields[entry.key] = entry.key === 'Name' ? String(value) : Number(value);
    }
    const removed = form.remove || {};
    const kept = character.inventory.filter(item => !removed[item.ref]);
    const effects: any = {};
    for (const item of kept) {
      const chosen = Object.entries(form.effects?.[item.ref] || {}).filter(([key, value]) => item.effects?.find(entry => entry.key === key)?.value !== value);
      if (chosen.length) effects[item.ref] = Object.fromEntries(chosen);
    }
    const panels: any = {};
    for (const panel of character.panels || []) {
      const chosen: any = {};
      for (const entry of panel.entries) {
        const value = form.panels?.[panel.id]?.[entry.key];
        if (value !== undefined && value !== '' && Number(value) !== Number(entry.value)) chosen[entry.key] = Number(value);
      }
      if (Object.keys(chosen).length) panels[panel.id] = chosen;
    }
    const found = {
      fields,
      quantities: changedValues(kept.filter(item => item.editable), form.quantities || {}, item => item.quantity),
      levels: changedValues(kept, form.levels || {}, item => item.level),
      infusions: changedValues(kept, form.infusions || {}, item => item.infusion),
      effects,
      panels,
    };
    const changes: any = { character: character.id };
    for (const [key, value] of Object.entries(found)) if (Object.keys(value).length) changes[key] = value;
    const remove = character.inventory.filter(item => removed[item.ref]).map(item => item.ref);
    if (remove.length) changes.remove = remove;
    if (form.add?.length) changes.add = form.add;
    return changes;
  }

  // Function = Has Changes
  function hasChanges(changes) {
    return Object.keys(changes).some(key => key !== 'character');
  }

  // Function = Kind Of File
  // What to call the file to open: every editor also opens its save folder.
  function fileKind(editor) {
    if (editor.files === 'memory.dat') return 'memory.dat';
    return editor.files?.startsWith('ue4savegame') ? 'ue4savegame' : 'userdata';
  }

  // Function = Is Ours
  function isOurs(editor) { return editor.author === 'Rival99900'; }

  // Function = Create Page
  function createPage({ document, api, actions, container, onBusy = (..._: any[]) => {} }) {
    const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
    const state: any = { catalogue: null, group: null, editor: null, target: '', fromLibrary: false,
      result: null, characterIndex: 0, form: null, catalog: null, view: 'hub', list: listState() };

    // Filters and choices of the lists, kept while the page is drawn again.
    function listState() {
      return { filter: '', category: items.ALL, bulkQuantity: 99, addCategory: '', addQuantity: 1, addCopies: 1, addLevel: 0,
        addInfusion: 0, open: new Set() };
    }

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
        // A group with one editor opens it at once.
        const card = button(document, '', () => {
          state.group = group;
          if (group.editors.length === 1) { void openSource(group.editors[0]); return; }
          state.view = 'group';
          render();
        }, 'se-tile');
        card.dataset.group = group.id;
        card.append(el(document, 'strong', 'se-tile-title', group.name),
          el(document, 'span', 'se-tile-detail', group.editors.map(editor => editor.short).join(' · ')));
        grid.append(card);
      }
      return [grid];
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
          el(document, 'span', 'se-tile-credit', isOurs(editor) ? t('Our own editor') : t`Editor by ${editor.author} (${editor.license})`));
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
      const alone = state.group.editors.length === 1;
      const nodes = [back(() => { state.view = alone ? 'hub' : 'group'; render(); }, alone ? t('All games') : state.group.name)];
      nodes.push(el(document, 'h3', 'se-heading', editor.name));
      const library = el(document, 'section', 'card se-source');
      library.append(el(document, 'h4', '', t('From your Library')));
      if (!state.saves) library.append(el(document, 'p', 'card-hint', t('Looking for this game in the Library…')));
      else if (!state.saves.length) {
        library.append(el(document, 'p', 'card-hint', t`No save of this game in the Library. Download it from the PS5 first (title ${editor.titleIds.slice(0, 3).join(', ')}…).`));
      } else {
        const list = el(document, 'ul', 'se-saves');
        for (const save of state.saves) {
          const item = el(document, 'li', 'se-save');
          const label = el(document, 'span', 'se-save-name', save.title || save.file);
          label.dataset.youtubePrivate = '';
          item.append(label, el(document, 'span', 'se-save-meta', `${titleOf(save.titleId)} · ${save.file}`),
            button(document, t('Decrypt and edit'), () => decryptAndEdit(save), 'btn-primary'));
          list.append(item);
        }
        library.append(list);
      }
      const local = el(document, 'section', 'card se-source');
      const kind = fileKind(editor);
      const row = el(document, 'div', 'se-actions');
      const file = button(document, t('Open a decrypted file…'), () => chooseLocal(true), '');
      const folder = button(document, t('Open a decrypted folder…'), () => chooseLocal(false), '');
      file.dataset.action = 'open-file';
      folder.dataset.action = 'open-folder';
      row.append(file, folder);
      local.append(el(document, 'h4', '', t('Already decrypted')),
        el(document, 'p', 'card-hint', kind === 'userdata'
          ? t('Open the decrypted save folder of the game, or one of its userdata files.')
          : t`Open the decrypted ${kind} file of the game, or the folder that holds it.`),
        row);
      const credit = el(document, 'p', 'card-hint se-credit');
      credit.append(isOurs(editor) ? t`GarlicTransfer Enhanced's own editor (${editor.license}).`
        : t`Based on the editor of ${editor.author} (${editor.license}).`, ' ');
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

    async function chooseLocal(file) {
      const target = await api.choose({ file, kind: fileKind(state.editor) });
      if (!target) return;
      state.fromLibrary = false;
      const found = file ? target : (await api.find(target)) || target;
      onBusy(true, t('Opening the save…'));
      try { await openEditor(found); } finally { onBusy(false); }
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
      // A userdata file opens its folder: show the character it holds.
      const name = String(target).split(/[\\/]/).pop();
      state.characterIndex = Math.max(0, state.data.characters.findIndex(item => item.file === name));
      state.catalog = null;
      state.list = listState();
      resetForm();
      state.view = 'editor';
      render();
    }

    function resetForm() {
      state.form = items.emptyForm();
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
      if (character.otherExport) wrap.append(otherExportView(character.otherExport));
      for (const warning of character.warnings || []) wrap.append(el(document, 'p', 'se-warning', warning));
      wrap.append(fieldsView(character));
      const parts = { character, data, form: state.form, view: state.list,
        loadCatalog: async () => (state.catalog ||= await api.catalog({ editor: state.editor.id })) };
      if (character.canAdd?.length) wrap.append(items.addView(document, parts));
      if (character.inventory.length) wrap.append(items.inventoryView(document, parts));
      for (const panel of character.panels || []) wrap.append(items.panelView(document, { panel, form: state.form, view: state.list }));
      const actionsRow = el(document, 'div', 'se-actions se-save-bar');
      const save = button(document, 'Save changes', () => saveChanges(character), 'btn-primary');
      save.dataset.action = 'save';
      actionsRow.append(save, button(document, 'Discard changes', () => { resetForm(); render(); }));
      if (state.message) wrap.append(el(document, 'p', state.messageError ? 'se-error' : 'se-done', state.message));
      if (state.result) wrap.append(resultView());
      wrap.append(actionsRow);
      return [wrap];
    }

    // Function = Other Export
    // Dark Souls II keeps the character and its bonfires in two files: said
    // when they come from two different exports.
    function otherExportView({ character, characterArea, world, worldArea }) {
      const box = el(document, 'section', 'card se-warning se-other-export');
      box.append(el(document, 'strong', '', t`These files do not come from the same export: ${character} was saved in ${characterArea}, ${world} in ${worldArea}.`),
        el(document, 'p', '', t`The bonfires below are the old ones, and putting ${world} back would undo progress. Export the whole save from the console again, then open that folder.`));
      return box;
    }

    // Function = Files To Put Back
    // An edit can write several files: with only one of them back on the
    // console, the game shows only a part of the changes.
    function putBackView(files) {
      const box = el(document, 'div', 'se-put-back');
      box.append(el(document, 'strong', '', t`Put these ${files.length} files back on the console together, or a part of the changes will be missing in the game:`));
      const list = el(document, 'ul', 'se-chips');
      for (const file of files) list.append(el(document, 'li', 'se-chip', file));
      box.append(list);
      return box;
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
        container.querySelector('.se-result, .se-error')?.scrollIntoView?.({ block: 'center' });
      }
    }

    function resultView() {
      const box = el(document, 'section', 'card se-result');
      box.append(el(document, 'h4', '', 'Saved'));
      const list = el(document, 'ul');
      for (const change of state.result.changes) list.append(el(document, 'li', '', change));
      box.append(list, el(document, 'p', 'card-hint', `Written: ${state.result.written.join(', ')}. The files before this change are kept in the Save Editor backups.`));
      // From the Library, the whole save is encrypted again: nothing to sort.
      if (!state.fromLibrary && state.result.putBack?.length > 1) box.append(putBackView(state.result.putBack));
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

  return { createPage, collectChanges, hasChanges, matchingSaves, fileKind };
});
