// The saves inside a game: choose them before the download, or while the PS5
// sends them.
//
// A game folder can hold dozens of saves, and the PS5 sends them all, one
// after the other. It gives a name only when it sends the file, so:
// - before: the names seen last time (or in the Library) can be ticked;
// - during: every save shows up when it comes; it can be skipped, and the
//   download can stop as soon as the right one is there.
(function (root, factory) {
  const api = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicSaveChoice = api;
})(typeof window !== 'undefined' ? window : globalThis, function (root) {
  'use strict';

  const t = (source, ...values) => (root.GarlicI18n ? root.GarlicI18n.t(source, ...values)
    : Array.isArray(source) ? source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '') : source);

  // ---- Names ----

  /** The same key for a PS4 save and its .bin file (poc/dt_save_choice.py). */
  const pairKey = name => String(name).toLowerCase().replace(/\.bin$/, '').replace(/^sdimg_/, '');
  const isCopy = name => pairKey(name).startsWith('sce_bu_');

  function size(bytes) {
    const units = ['B', 'KB', 'MB', 'GB'];
    let value = Math.max(0, Number(bytes) || 0), unit = 0;
    for (; value >= 1024 && unit < units.length - 1; unit++) value /= 1024;
    return `${value.toFixed(unit === 0 || value >= 100 ? 0 : 1)} ${units[unit]}`;
  }

  function date(seconds) {
    if (!(seconds > 0)) return '';
    return new Date(seconds * 1000).toLocaleString(root.document?.documentElement.lang || undefined, { dateStyle: 'medium', timeStyle: 'short' });
  }

  /** One line for each save: a PS4 save and its .bin file are one. */
  function saves(files = []) {
    const found = new Map();
    for (const file of files) {
      if (!file?.name) continue;
      const key = pairKey(file.name);
      const save = found.get(key) || { key, name: '', names: [], size: 0, modified: 0, local: false, copy: isCopy(file.name) };
      if (!save.name || !/\.bin$/i.test(file.name)) save.name = file.name;
      save.names.push(file.name);
      save.size += Number(file.size) || 0;
      save.modified = Math.max(save.modified, Number(file.modified) || 0);
      save.local ||= Boolean(file.local);
      found.set(key, save);
    }
    return [...found.values()];
  }

  // The names of the slots, for the games that have an editor.
  let editors = null;
  async function editorOf(titleId) {
    editors ??= Promise.resolve(root.saveEditors?.list?.()).then(catalogue => (catalogue?.groups || []).flatMap(group => group.editors || group.games || [])).catch(() => []);
    const wanted = String(titleId || '').toUpperCase();
    return (await editors).find(editor => (editor.titleIds || editor.titles || []).some(id => String(id).toUpperCase() === wanted)) || null;
  }
  function slotName(name, editor) {
    const library = root.GarlicSaveEditorLibrary;
    return library ? library.nameOf(editor, name) : { name: String(name).replace(/^sdimg_/i, ''), order: 0 };
  }

  // ---- Page ----

  function el(document, tag, className = '', text = '') {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text) node.textContent = text;
    return node;
  }

  function describe(document, save, editor) {
    const text = el(document, 'span', 'save-choice-text');
    const shown = slotName(save.name, editor).name;
    const name = el(document, 'strong', 'save-choice-name', shown);
    const facts = [isCopy(save.name) && save.copy === undefined ? t('Copy made by the PS5') : '', shown === save.name.replace(/^sdimg_/i, '') ? '' : save.name, date(save.modified)].filter(Boolean).join(' · ');
    name.title = save.name;
    for (const node of [name, text]) node.dataset.i18nSkip = '';
    text.append(name);
    if (facts) text.append(el(document, 'span', 'save-choice-facts', facts));
    return text;
  }

  /**
   * Asks which saves of a game to download. Resolves to a rule for the backend
   * ({} = everything), or null when the window is closed.
   */
  async function ask(document, entry) {
    const editor = await editorOf(entry.title);
    const known = saves(entry.inside).map(save => ({ ...save, order: slotName(save.name, editor).order ?? 0 }))
      .sort((a, b) => Number(a.copy) - Number(b.copy) || a.order - b.order || a.name.localeCompare(b.name, undefined, { numeric: true }));
    const dialog = el(document, 'dialog', 'modal save-choice') as HTMLDialogElement;
    dialog.setAttribute('aria-labelledby', 'saveChoiceTitle');
    const title = el(document, 'h2', '', t('Which saves do you want?'));
    title.id = 'saveChoiceTitle';
    const game = el(document, 'p', 'save-choice-game', `${entry.name || entry.title} · ${size(entry.size)}`);
    game.dataset.i18nSkip = '';
    dialog.append(title, game);

    const picked = new Set();
    const main = el(document, 'button', 'btn-primary') as HTMLButtonElement;
    const all = el(document, 'button', '', t('Download everything')) as HTMLButtonElement;
    const cancel = el(document, 'button', '', t('Cancel')) as HTMLButtonElement;
    for (const button of [main, all, cancel]) button.type = 'button';
    const line = (label, checked) => {
      const row = el(document, 'label', 'checkbox save-choice-option');
      const box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = checked;
      row.append(box, ` ${label}`);
      return { row, box };
    };
    let rule;

    if (known.length) {
      const search = document.createElement('input');
      search.type = 'search';
      search.placeholder = t('Search a save');
      search.setAttribute('aria-label', search.placeholder);
      const every = line(t('Select all'), false);
      const tools = el(document, 'div', 'save-choice-tools');
      tools.append(every.row, search);
      const list = el(document, 'ul', 'save-choice-list');
      const boxes = known.map(save => {
        const item = el(document, 'li');
        const label = el(document, 'label', 'save-choice-row');
        const box = document.createElement('input');
        box.type = 'checkbox';
        box.checked = picked.has(save.key);
        box.addEventListener('change', () => { if (box.checked) picked.add(save.key); else picked.delete(save.key); refresh(); });
        label.append(box, describe(document, save, editor));
        if (save.copy) label.append(el(document, 'span', 'save-choice-badge', t('Copy made by the PS5')));
        if (save.local) label.append(el(document, 'span', 'save-choice-badge', t('On this PC')));
        const weight = el(document, 'span', 'save-choice-size', size(save.size));
        label.append(weight);
        item.append(label);
        list.append(item);
        return { save, box, item, words: `${save.name} ${slotName(save.name, editor).name}`.toLowerCase() };
      });
      const news = line(t('Also the saves that are not in this list'), false);
      const visible = () => boxes.filter(row => !row.item.hidden);
      const refresh = () => {
        const chosen = known.filter(save => picked.has(save.key));
        const shown = visible();
        const ticked = shown.filter(row => row.box.checked).length;
        every.box.checked = shown.length > 0 && ticked === shown.length;
        every.box.indeterminate = ticked > 0 && ticked < shown.length;
        main.textContent = t`Download ${chosen.length} save(s) · ${size(chosen.reduce((sum, save) => sum + save.size, 0))}`;
        main.disabled = !chosen.length;
      };
      every.box.addEventListener('change', () => {
        const { checked } = every.box;
        for (const row of visible()) {
          row.box.checked = checked;
          if (checked) picked.add(row.save.key); else picked.delete(row.save.key);
        }
        refresh();
      });
      search.addEventListener('input', () => {
        const wanted = search.value.trim().toLowerCase();
        for (const row of boxes) row.item.hidden = !row.words.includes(wanted);
        refresh();
      });
      refresh();
      dialog.append(tools, list, news.row, el(document, 'p', 'modal-hint', entry.insideComplete
        ? t('This is what the PS5 sent last time. The download stops by itself as soon as your saves have arrived.')
        : t('These are the saves seen so far: there may be others on the PS5. The download stops by itself as soon as your saves have arrived.')));
      rule = () => ({
        only: known.filter(save => picked.has(save.key)).map(save => save.name),
        ...(news.box.checked ? { known: known.map(save => save.name) } : {}),
      });
    } else {
      dialog.append(el(document, 'p', '', t('The PS5 gives the names of the saves only while it sends them. Start the download: each save appears as it arrives, and you can skip it or stop as soon as you have the one you want.')));
      const label = el(document, 'label', 'save-choice-words', t('Keep only the saves with this in their name (optional)'));
      const words = document.createElement('input');
      words.type = 'text';
      words.spellcheck = false;
      label.append(words);
      const copies = line(t('Leave out the copies made by the PS5'), true);
      main.textContent = t('Start and choose as they arrive');
      dialog.append(label, copies.row);
      rule = () => ({
        ...(words.value.trim() ? { contains: words.value.split(/[,;]+/).map(word => word.trim()).filter(Boolean) } : {}),
        ...(copies.box.checked ? { copies: false } : {}),
      });
    }
    const actions = el(document, 'div', 'modal-actions');
    actions.append(main, all, cancel);
    dialog.append(actions);
    document.body.append(dialog);
    return new Promise(resolve => {
      let answer = null;
      main.addEventListener('click', () => { answer = rule(); dialog.close(); });
      all.addEventListener('click', () => { answer = {}; dialog.close(); });
      cancel.addEventListener('click', () => dialog.close());
      dialog.addEventListener('close', () => { dialog.remove(); resolve(answer); });
      dialog.showModal();
    });
  }

  /** The card that follows a download, save by save. `steer` talks to the backend. */
  function live(document, { steer, entryOf }) {
    const card = el(document, 'section', 'card save-live');
    card.hidden = true;
    card.setAttribute('aria-label', t('Saves that arrive'));
    const head = el(document, 'div', 'save-live-head');
    const title = el(document, 'h3', 'save-live-title');
    title.dataset.i18nSkip = '';
    const figures = el(document, 'span', 'save-live-figures');
    head.append(title, figures);
    const bar = el(document, 'div', 'save-live-bar');
    const fill = el(document, 'div', 'save-live-fill');
    bar.append(fill);
    const list = el(document, 'ul', 'save-choice-list save-live-list');
    const actions = el(document, 'div', 'save-live-actions');
    const after = el(document, 'button', 'btn-primary', t('Stop after this save')) as HTMLButtonElement;
    const now = el(document, 'button', '', t('Stop now and keep what has arrived')) as HTMLButtonElement;
    const hide = el(document, 'button', '', t('Hide')) as HTMLButtonElement;
    for (const button of [after, now, hide]) button.type = 'button';
    actions.append(after, now, hide);
    card.append(head, bar, list, actions);

    const STATES = { receiving: t('Arriving'), skipping: t('Skipped, still arriving'), kept: t('Downloaded'), skipped: t('Skipped') };
    let entryId = null;
    let editor = null;
    let rows = new Map();
    let running = false;

    function begin() {
      running = true;
      entryId = null;
      card.hidden = true;
    }

    function open(event) {
      entryId = event.entryId;
      rows = new Map();
      list.replaceChildren();
      const entry = entryOf(event.entryId) || {};
      title.textContent = entry.name || entry.title || String(event.entryId);
      editor = null;
      void editorOf(entry.title).then(found => {
        editor = found;
        for (const row of rows.values()) row.text.replaceChildren(...describe(document, row.save, editor).childNodes);
      });
      after.disabled = now.disabled = false;
      after.textContent = t('Stop after this save');
      now.textContent = t('Stop now and keep what has arrived');
      after.hidden = now.hidden = false;
      card.hidden = false;
    }

    function file(event) {
      if (!running || !event?.name) return;
      if (event.entryId !== entryId) open(event);
      let row = rows.get(event.name);
      if (!row) {
        const save = { name: event.name, modified: event.modified };
        const item = el(document, 'li', 'save-live-row');
        const text = describe(document, save, editor);
        const state = el(document, 'span', 'save-live-state');
        const skip = el(document, 'button', 'save-live-skip', t('Skip')) as HTMLButtonElement;
        skip.type = 'button';
        skip.addEventListener('click', () => {
          skip.disabled = true;
          void Promise.resolve(steer({ action: 'skip', entryId: event.entryId, name: event.name })).catch(() => {});
        });
        item.append(el(document, 'span', 'save-live-icon'), text, state, el(document, 'span', 'save-choice-size', size(event.size)), skip);
        const low = list.scrollHeight - list.scrollTop - list.clientHeight < 40;
        list.append(item);
        if (low) list.scrollTop = list.scrollHeight;
        row = { save, item, text, state, skip };
        rows.set(event.name, row);
      }
      row.item.dataset.state = event.state;
      row.state.textContent = STATES[event.state] || '';
      row.skip.hidden = event.state !== 'receiving';
      row.done = event.state === 'kept';
      count(event.entryReceived, event.entryTotal);
    }

    function count(received, total) {
      const kept = [...rows.values()].filter(row => row.done).length;
      figures.textContent = `${t`${kept} save(s) downloaded`} · ${size(received)} / ${size(total)}`;
      fill.style.width = total > 0 ? `${Math.min(100, received / total * 100)}%` : '0';
    }
    /** Between two files: the bytes of the one that arrives. */
    function progress(event) {
      if (!running || event.entryId !== entryId || event.complete) return;
      const row = rows.get(String(event.path).split('/').pop());
      if (row) row.state.textContent = `${STATES.receiving} · ${event.total ? Math.floor(event.received / event.total * 100) : 0}%`;
    }

    function end() {
      running = false;
      if (card.hidden) return;
      after.hidden = now.hidden = true;
      for (const row of rows.values()) {
        row.skip.hidden = true;
        if (row.item.dataset.state === 'receiving' || row.item.dataset.state === 'skipping') { row.item.dataset.state = 'skipped'; row.state.textContent = STATES.skipped; }
      }
      if (rows.size < 2) card.hidden = true;
    }

    const stop = (button, when) => button.addEventListener('click', () => {
      after.disabled = now.disabled = true;
      button.textContent = t('Stopping…');
      void Promise.resolve(steer({ action: 'stop', when })).catch(() => {});
    });
    stop(after, 'file');
    stop(now, 'now');
    hide.addEventListener('click', () => { card.hidden = true; });
    return { card, begin, file, progress, end };
  }

  return { ask, live, saves, pairKey, isCopy, size };
});
