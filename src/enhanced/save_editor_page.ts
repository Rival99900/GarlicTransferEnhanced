// GarlicTransfer Enhanced: the Save Editor page (0.6.0, new interface in 0.6.1).
//
// Hub (one card for each game) → source (a Library save of this game, decrypted
// here, or a decrypted save already on the PC) → editor.
// The hub and the source step follow the app language; the editor itself stays
// in English, like the original editors (data-i18n-skip).
//
// The editor: the header (character, level), the tabs (save_editor_views and
// save_editor_items) and the bar at the bottom, which lists the changes, undoes
// them one by one and saves them. Nothing is written before Save.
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

  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const pictures = root?.GarlicSaveEditorPictures || require('./save_editor_pictures.js');
  const items = root?.GarlicSaveEditorItems || require('./save_editor_items.js');
  const views = root?.GarlicSaveEditorViews || require('./save_editor_views.js');
  const vice = root?.GarlicSaveEditorVice || require('./save_editor_vice.js');
  const five = root?.GarlicSaveEditorFive || require('./save_editor_five.js');
  const pals = root?.GarlicSaveEditorPals || require('./save_editor_pals.js');
  const maps = root?.GarlicSaveEditorMap || require('./save_editor_map.js');
  const bench = root?.GarlicSaveEditorWorkshop || require('./save_editor_workshop.js');
  const libraryList = root?.GarlicSaveEditorLibrary || require('./save_editor_library.js');
  const support = root?.GarlicSaveEditorSupport || require('./save_editor_support.js');
  const { el, button } = items;
  const HISTORY = 200;
  const MONEY = ['money:bank', 'Souls', 'Runes', 'Ergo', 'Murks', 'Sigs', 'Money', 'Lei', 'CP', 'Points'];
  const PICTURE_SIZE = 128;

  // Function = Title Of
  function titleOf(titleId) { return String(titleId || '').toUpperCase().slice(0, 9); }

  // Function = Matching Saves
  // Library saves of the editor's game: by title ID (CUSA for the PS4 game,
  // PPSA for the PS5 one), or by name when not every ID is known. The two games
  // of the Origins Collection share an ID: `folder` says which save is whose.
  // `others` are the IDs of the other editors: Resident Evil 4 is two games.
  // `names` are their names: "Xenoverse 2" is not a save of "Xenoverse".
  function matchingSaves(saves, editor, others = new Set(), names: string[] = []) {
    const wanted = new Set(editor.titleIds || []);
    const name = String(editor.titleName || '').toLowerCase();
    const folder = editor.folder && new RegExp(editor.folder, 'i');
    const longer = names.map(other => other.toLowerCase()).filter(other => other !== name && other.includes(name));
    const named = title => name && title.includes(name) && !longer.some(other => title.includes(other));
    return saves.filter(save => (wanted.has(titleOf(save.titleId)) || (!others.has(titleOf(save.titleId)) && named(String(save.title || '').toLowerCase())))
      && (!folder || folder.test(libraryList.plainName(save.file).replace(/^sce_bu_/i, ''))));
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
  // What the editor view changed, in the format of the save editors
  // (src-tauri/core/src/save_editors/common.rs).
  function collectChanges(character, form, data: any = {}) {
    const fields: any = {};
    for (const entry of character.fields) {
      if (!entry.editable || !(entry.key in form.fields)) continue;
      const value = form.fields[entry.key];
      if (String(value) !== String(entry.value)) fields[entry.key] = typeof entry.value === 'string' || entry.key === 'Name' ? String(value) : Number(value);
    }
    const removed = form.remove || {};
    const replaced = form.replace || {};
    const kept = character.inventory.filter(item => !removed[item.ref]);
    // A replaced item takes its upgrade with it.
    const same = kept.filter(item => !replaced[item.ref]);
    const effects: any = {};
    const move: any = {};
    const replace: any = {};
    for (const item of kept) {
      const chosen = Object.entries(form.effects?.[item.ref] || {}).filter(([key, value]) => String(item.effects?.find(entry => entry.key === key)?.value) !== String(value));
      if (chosen.length) effects[item.ref] = Object.fromEntries(chosen);
      if (form.move?.[item.ref] && form.move[item.ref] !== (item.place || 'bag')) move[item.ref] = form.move[item.ref];
      if (replaced[item.ref]) {
        const { id, category, level, infusion } = replaced[item.ref];
        replace[item.ref] = { id, category, ...(level ? { level: Number(level) } : {}), ...(infusion ? { infusion: Number(infusion) } : {}) };
      }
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
      levels: changedValues(same, form.levels || {}, item => item.level),
      infusions: changedValues(same, form.infusions || {}, item => item.infusion),
      effects,
      replace,
      move,
      panels,
    };
    const changes: any = { character: character.id };
    for (const [key, value] of Object.entries(found)) if (Object.keys(value).length) changes[key] = value;
    const repair = same.filter(item => form.repair?.[item.ref]).map(item => item.ref);
    if (repair.length) changes.repair = repair;
    const remove = character.inventory.filter(item => removed[item.ref]).map(item => item.ref);
    if (remove.length) changes.remove = remove;
    const garage = vice.collectGarage(form);
    if (garage) changes.garage = garage;
    const parking = character.parking && five.collectParking(data, character, form);
    if (parking) changes.parking = parking;
    if (character.creatures) Object.assign(changes, pals.collectPals(character, form));
    const pickedUp = maps.collectMap(character, form);
    if (pickedUp.length) changes.found = pickedUp;
    const workshop = bench.collectWorkshop(character, form);
    if (Object.keys(workshop).length) changes.workshop = workshop;
    if (form.look) changes.look = { id: form.look.id, parts: form.look.parts };
    if (form.add?.length) changes.add = form.add.map(({ icon, ...item }) => item);
    return changes;
  }

  // Function = Has Changes
  function hasChanges(changes) {
    return Object.keys(changes).some(key => key !== 'character');
  }

  // Function = Kind Of File
  // What to call the file to open: every editor also opens its save folder.
  function fileKind(editor) {
    if (editor.id === 'gta-6') return 'SARC0000';
    if (editor.id === 'gta-5') return 'SGTA50000';
    if (/^dying-light/.test(editor.id)) return editor.files;
    if (editor.id.startsWith('ghost-of')) return 'dis.dat';
    if (editor.id === 'nfs-rivals') return 'DATA';
    if (editor.id === 'nfs-hot-pursuit') return 'MUD64…NFS11Save';
    if (editor.id === 'god-of-war-3') return 'SAVEDATA';
    if (editor.id === 'god-of-war-ragnarok') return 'GOWRSAVE';
    if (['memory.dat', 'USR-DATA', 'SYSTEM.DAT', 'DATA0.DAT', 'savegame00.sav', 'savedata.bin', 'VMC0.card', 'FILENAME.DAT', 'SDATA000.DAT', 'APP.BIN', 'slot0.bin', 'Flowcharts.qdsav', 'SAVE-00', 'MainGameSaveData'].includes(editor.files)) return editor.files;
    if (editor.id === 'witcher-3') return 'Manual….sav';
    if (editor.id === 'palworld') return '….Level';
    if (editor.id === 'solo-leveling-arise-overdrive') return 'LocalSave_….db';
    if (editor.id === 'forza-horizon-5' || /\.save$/.test(editor.files || '')) return editor.files;
    if (/\.whs$/.test(editor.files || '')) return 'save….whs';
    if (/\.bin$/.test(editor.files || '')) return 'data….bin';
    if (editor.files?.startsWith('ue4savegame')) return 'ue4savegame';
    return /\.(sav|dat|ttp)\b/i.test(editor.files || '') ? editor.files.split(', ')[0] : 'userdata';
  }

  // Function = Findable
  // The other ways to look for a game: its short name, "GTA 5" for GTA V, or its
  // title ID (only for a text like one, or the 5 of "GTA 5" is in every ID).
  const NUMERALS = { I: 1, II: 2, III: 3, IV: 4, V: 5, VI: 6 };
  function findable(editor, text = '') {
    const names = `${editor.name} ${editor.short || ''}`;
    return `${names} ${names.replace(/\b(?:I{1,3}|IV|VI?)\b/g, sign => NUMERALS[sign])}${/^\s*(?:cusa|ppsa)/i.test(text) ? ` ${editor.titleIds.join(' ')}` : ''}`;
  }

  // The list of games: how many on a page, and the choice of those without a saga.
  const PER_PAGE = 20;
  const ALONE = 'alone';

  // Function = Is Locked
  // A game whose own key is not known: its card says why.
  function isLocked(editor) { return editor.status === 'locked'; }

  // Function = Is Ours
  function isOurs(editor) { return editor.author === 'Rival99900'; }

  // Function = Listed Changes
  // One line for each change, with what undoes it.
  function listChanges(character, form, data: any = {}) {
    const changes = collectChanges(character, form, data);
    const lines = [];
    for (const [key, value] of Object.entries(changes.fields || {})) {
      const entry = character.fields.find(other => other.key === key);
      const text = now => (entry.time ? items.hours(now) : entry.options ? entry.options[Number(now)] ?? '?' : now);
      lines.push({ text: `${entry.label}: ${text(entry.value)} → ${text(value)}`, icon: 'soul', undo: now => { delete now.fields[key]; } });
    }
    for (const item of character.inventory) {
      const now = items.current(item, form);
      const what = [];
      if (now.removed) what.push('removed');
      else {
        if (changes.replace?.[item.ref]) what.push(`replaced with ${now.name}${now.level ? ` +${now.level}` : ''}`);
        if (changes.levels?.[item.ref] !== undefined) what.push(`+${item.level} → +${now.level}`);
        if (changes.infusions?.[item.ref] !== undefined) what.push(items.infusionName(character, now) || 'no infusion');
        if (changes.quantities?.[item.ref] !== undefined) what.push(`× ${item.quantity} → ${now.quantity}`);
        if (changes.effects?.[item.ref]) what.push('effects');
        if (changes.repair?.includes(item.ref)) what.push('repaired');
        if (changes.move?.[item.ref]) what.push(now.place === 'box' ? 'stored' : 'taken out of the storage');
      }
      if (what.length) lines.push({ text: `${item.name}: ${what.join(', ')}`, icon: icons.iconOf(now), undo: next => items.forget(next, item.ref) });
    }
    (form.add || []).forEach((item, index) => lines.push({ text: `Add ${item.name}${item.level ? ` +${item.level}` : ''} × ${item.quantity === undefined ? item.copies : item.copies > 1 ? `${item.quantity}, ${item.copies} stacks` : item.quantity}`, icon: icons.iconOf(item), undo: now => { now.add.splice(index, 1); } }));
    for (const [id, values] of Object.entries<any>(changes.panels || {})) {
      const panel = character.panels.find(other => other.id === id);
      for (const [key, value] of Object.entries<any>(values)) {
        const entry = panel.entries.find(other => String(other.key) === key);
        lines.push({ text: `${panel.title}: ${entry.label} → ${entry.toggle ? (value ? 'on' : 'off') : entry.time ? items.hours(value) : entry.options ? entry.options[value] : value}`, icon: 'gear', undo: now => { delete now.panels[id][key]; } });
      }
    }
    return [...lines, ...vice.listVice(data, form), ...(character.parking ? five.listParking(data, character, form) : []), ...(character.creatures ? pals.listPals(data, character, form) : []), ...maps.listMap(character, form), ...bench.listWorkshop(character, form)];
  }

  // Function = Create Page
  function createPage({ document, api, actions, container, onBusy = (..._: any[]) => {}, onDrawn = () => {} }) {
    const state: any = { catalogue: null, group: null, editor: null, target: '', fromLibrary: false, saves: null, counts: null,
      result: null, message: '', characterIndex: 0, sheets: new Map(), catalog: null, view: 'hub', tab: 'character', review: false };
    let parts: any = {}; // the parts of the editor that are drawn again on their own

    function render() {
      container.replaceChildren(...view());
      // The editor needs the height: the title of the page makes room for it.
      container.closest('.page')?.classList.toggle('se-editing', state.view === 'editor');
      onDrawn();
    }

    function view() {
      if (!state.catalogue) return [el(document, 'p', 'card-hint', t('Loading the editors…'))];
      if (state.view === 'source') return sourceView();
      if (state.view === 'editor') return editorView();
      return hubView();
    }

    function accent(node, id) {
      const theme = icons.themeOf(id);
      node.style.setProperty('--se-accent', theme.accent);
      return icons.icon(document, theme.emblem, 'se-icon se-emblem');
    }

    // The image of the game, with its emblem behind it.
    function cover(node, id, className = 'se-cover') {
      const art = el(document, 'span', className);
      const image = el(document, 'img');
      image.alt = '';
      image.decoding = 'async';
      image.addEventListener('error', () => image.remove(), { once: true });
      image.src = `enhanced/covers/${id}.webp`;
      art.append(accent(node, id), image);
      return art;
    }

    // What an editor can change, in one word each ("can" in editors.json).
    const ABILITIES: Record<string, [string, () => string]> = {
      god: ['shield', () => t('God mode')], ammo: ['ammo', () => t('Infinite ammo')], magic: ['spell', () => t('Magic')], items: ['bag', () => t('Items')], money: ['soul', () => t('Money')],
      level: ['level', () => t('Level')], stats: ['heart', () => t('Stats')], skills: ['star', () => t('Skills')], weapons: ['sword', () => t('Weapons')], outfits: ['body', () => t('Outfits')], vehicles: ['car', () => t('Vehicles')],
      map: ['map', () => t('Map')], teleport: ['arrow', () => t('Teleport')], story: ['check', () => t('Missions')], storage: ['chest', () => t('Storage')], unlocks: ['key', () => t('Unlocks')], world: ['gear', () => t('World')], trophies: ['trophy', () => t('Trophies')],
    };
    function abilities(editor, most = Infinity) {
      const can = (editor.can || []).filter(one => ABILITIES[one]);
      const row = el(document, 'span', 'se-can');
      // One more chip than "+1" takes the same room.
      const shown = can.length > most + 1 ? can.slice(0, most) : can;
      for (const one of shown) {
        const chip = el(document, 'span', `se-can-one${one === 'god' ? ' se-can-main' : ''}`);
        chip.append(icons.icon(document, ABILITIES[one][0], 'se-icon'), el(document, 'span', '', ABILITIES[one][1]()));
        row.append(chip);
      }
      if (shown.length < can.length) {
        const more = el(document, 'span', 'se-can-one se-can-more', `+${can.length - shown.length}`);
        more.title = can.slice(shown.length).map(one => ABILITIES[one][1]()).join(', ');
        row.append(more);
      }
      row.hidden = !can.length;
      return row;
    }

    // ── Hub ──
    // One card for each game.
    function tile(group, editor) {
      const card = button(document, '', () => { state.group = group; void openSource(editor); }, 'se-tile');
      card.dataset.group = group.id;
      card.dataset.editor = editor.id;
      const art = cover(card, editor.id);
      const text = el(document, 'span', 'se-tile-text');
      const locked = isLocked(editor);
      card.classList.toggle('se-tile-locked', locked);
      text.append(el(document, 'strong', 'se-tile-title', editor.name), el(document, 'span', 'se-tile-detail', editor.platforms.join(', ')), abilities(editor, 4),
        el(document, 'span', 'se-tile-credit', locked ? t('Not editable yet: click to see why') : isOurs(editor) ? t('Our own editor') : editor.notice ? t`Based on the editor of ${editor.author} (${editor.license}).` : t`Editor by ${editor.author} (${editor.license})`));
      card.append(art, text);
      const count = state.counts?.[editor.id];
      if (count) {
        const badge = el(document, 'span', 'se-tile-count', String(count));
        badge.title = t`${count} saves in your Library`;
        art.append(badge);
      }
      return card;
    }

    // A row of buttons where one is chosen: [id, label, icon, how many].
    function chooser(className, label, choices, chosen, choose) {
      const row = el(document, 'div', className);
      row.setAttribute('role', 'group');
      row.setAttribute('aria-label', label);
      for (const [id, text, emblem, count] of choices) {
        const one = button(document, '', () => choose(id), 'se-choice');
        one.dataset.choice = id;
        one.setAttribute('aria-pressed', String(id === chosen));
        if (emblem) one.append(accent(one, emblem));
        one.append(el(document, 'span', '', text), el(document, 'span', 'se-cat-count', String(count)));
        row.append(one);
      }
      return row;
    }

    function hubView() {
      const games = state.catalogue.groups.flatMap(group => group.editors.map(editor => ({ group, editor, name: editor.name })));
      const grid = el(document, 'div', 'se-grid');
      const top = el(document, 'div', 'se-hub-filters');
      const pager = el(document, 'nav', 'se-pager');
      const tools = el(document, 'div', 'se-toolbar se-hub-tools');
      const search = el(document, 'input', 'se-search');
      const mine = el(document, 'label', 'se-check');
      const only = el(document, 'input');
      const none = el(document, 'p', 'se-empty', t('No game matches your search.'));
      pager.setAttribute('aria-label', t('All games'));
      search.type = 'search'; search.value = state.hubFilter || ''; search.placeholder = t('Search a game');
      search.setAttribute('aria-label', search.placeholder);
      only.type = 'checkbox'; only.checked = Boolean(state.hubMine);
      mine.hidden = !Object.values(state.counts || {}).some(Boolean);
      mine.append(only, el(document, 'span', '', t('Only the games of my Library')));

      const turn = page => { state.hubPage = page; draw(); grid.querySelector('.se-tile')?.focus({ preventScroll: true }); (top.closest('.page') || top).scrollIntoView?.({ block: 'start' }); };
      const draw = () => {
        const status = ({ editor }) => !state.hubStatus || isLocked(editor) === (state.hubStatus === 'locked');
        const saga = ({ group }) => !state.hubSaga || (state.hubSaga === ALONE ? group.editors.length === 1 : group.id === state.hubSaga);
        const owned = ({ editor }) => !state.hubMine || state.counts?.[editor.id];
        // Each number is what the button would show, with the other choices kept.
        const words = items.matching(games.map(one => ({ ...one, note: findable(one.editor, search.value) })), search.value).filter(owned);
        const inStatus = words.filter(status);
        const sagas = state.catalogue.groups.filter(group => group.editors.length > 1);
        const found = inStatus.filter(saga);
        top.replaceChildren(
          chooser('se-sagas', t('All games'), [['', t('All games'), '', inStatus.length],
            ...sagas.map(group => [group.id, group.name, group.editors[0].id, inStatus.filter(one => one.group === group).length]),
            [ALONE, t('Other games'), '', inStatus.filter(one => one.group.editors.length === 1).length]], state.hubSaga || '', id => { state.hubSaga = id; state.hubPage = 0; draw(); }),
          chooser('se-states', t('Everything'), [['', t('Everything'), '', words.filter(saga).length], ['open', t('Can be edited'), '', words.filter(saga).filter(one => !isLocked(one.editor)).length],
            ['locked', t('Not editable yet'), '', words.filter(saga).filter(one => isLocked(one.editor)).length]], state.hubStatus || '', id => { state.hubStatus = id; state.hubPage = 0; draw(); }));
        const pages = Math.max(1, Math.ceil(found.length / PER_PAGE));
        const page = Math.min(state.hubPage || 0, pages - 1);
        grid.replaceChildren(...found.slice(page * PER_PAGE, (page + 1) * PER_PAGE).map(one => tile(one.group, one.editor)));
        none.hidden = found.length > 0;
        pager.hidden = pages < 2;
        const step = (label, to, className) => {
          const one = button(document, label, () => turn(to), className);
          one.disabled = to < 0 || to >= pages;
          return one;
        };
        pager.replaceChildren(step(t('Previous'), page - 1, 'se-page-step'), ...Array.from({ length: pages }, (_, at) => {
          const one = step(String(at + 1), at, 'se-page');
          if (at === page) one.setAttribute('aria-current', 'page');
          return one;
        }), step(t('Next'), page + 1, 'se-page-step'));
      };
      search.addEventListener('input', () => { state.hubFilter = search.value; state.hubPage = 0; draw(); });
      only.addEventListener('change', () => { state.hubMine = only.checked && !mine.hidden; state.hubPage = 0; draw(); });
      tools.append(search, mine);
      draw();
      return [tools, top, grid, none, pager, support.view(document, api), el(document, 'p', 'card-hint se-trademarks', t('Game names and images belong to their publishers. This app is not affiliated with them.'))];
    }

    const allEditors = () => state.catalogue.groups.flatMap(group => group.editors);
    const names = () => allEditors().map(editor => editor.titleName || '');
    const idsOfOthers = editor => new Set(allEditors().filter(other => other.id !== editor.id).flatMap(other => other.titleIds || []));

    // How many saves of each game the Library holds.
    async function countSaves() {
      const saves = await librarySaves();
      state.counts = Object.fromEntries(allEditors().map(editor => [editor.id, matchingSaves(saves, editor, idsOfOthers(editor), names()).filter(save => !libraryList.nameOf(editor, save.file).other).length]));
      if (state.view === 'hub') render();
    }

    // Asking for the Library can read it again, which says that it changed.
    let asking = false;
    async function librarySaves() {
      asking = true;
      try { return await actions.run('save-editor-library') || []; } finally { asking = false; }
    }

    // Function = Refresh Saves
    // The Library changed (a download ended, a save was removed): the open page follows.
    async function refreshSaves() {
      if (asking || !state.catalogue || state.view === 'editor') return;
      const { editor } = state;
      if (state.view === 'hub') { await countSaves(); return; }
      const saves = matchingSaves(await librarySaves(), editor, idsOfOthers(editor), names());
      if (state.view !== 'source' || state.editor !== editor || JSON.stringify(saves) === JSON.stringify(state.saves)) return;
      state.saves = saves;
      render();
    }

    // ── Source ──
    async function openSource(editor) {
      state.editor = editor;
      state.view = 'source';
      state.saves = null;
      state.pictureNote = '';
      state.choices = null;
      forgetProblem();
      onBusy(false); // the message of the last game goes with it
      await loadPictures(editor);
      render();
      const saves = await librarySaves();
      if (state.editor !== editor || state.view !== 'source') return;
      state.saves = matchingSaves(saves, editor, idsOfOthers(editor), names());
      render();
    }

    function sourceView() {
      const editor = state.editor;
      const nodes = [back(() => { state.view = 'hub'; forgetProblem(); onBusy(false); render(); }, t('All games'))];
      const banner = el(document, 'header', 'se-banner');
      const title = el(document, 'div', 'se-banner-text');
      title.append(el(document, 'h3', 'se-heading', editor.name), el(document, 'span', 'se-tile-detail', editor.platforms.join(', ')), abilities(editor));
      banner.append(cover(banner, editor.id, 'se-cover se-banner-cover'), title);
      nodes.push(banner);
      if (isLocked(editor)) {
        // In words anyone understands: what stops us, then what works all the same.
        const why = el(document, 'section', 'card se-source');
        why.append(el(document, 'h4', '', t('Why can’t I edit this game yet?')),
          el(document, 'p', '', editor.why === 'numbers' ? t('The save opens, but it is a long list of numbers without names: nothing says which one is your money and which one is your level. To find out, we need two saves, one before you spend points in the game and one right after, with the numbers you see on the screen.')
            : editor.why === 'online' ? t('Your progress is not on your console: the game keeps it on its own servers, on the Internet. The file of the console only holds a few settings, so changing it would change nothing in the game.')
            : editor.why === 'seal' ? t('The app can open this save and read it, but the game puts a seal on each of its files, like the wax on a letter. As long as nobody knows how to make a new seal, the game can see that a file was changed and refuse it.')
            : t('The game puts its own padlock on the save, as well as the one of the PS5. The app opens the one of the PS5, but nobody has found the key of the other one yet. As long as it stays closed, no tool can change your money or your items.')));
        const still = el(document, 'section', 'card se-source');
        const list = el(document, 'ul', 'se-still');
        for (const [icon, text] of [['fetch', t('Download the saves of this game from your PS5.')], ['key', t('Sign them again so that they work on another account.')], ['chest', t('Send them to a PS5, or keep a copy on this computer.')]]) {
          const line = el(document, 'li');
          line.append(icons.icon(document, icon), el(document, 'span', '', text));
          list.append(line);
        }
        still.append(el(document, 'h4', '', t('What you can already do')), list);
        if (editor.why !== 'online') still.append(el(document, 'p', 'card-hint', t('The editor will appear here with an update, as soon as it is possible. You have nothing to do.')));
        nodes.push(why, still);
        return nodes;
      }
      const library = el(document, 'section', 'card se-source');
      library.append(el(document, 'h4', '', t('From your Library')));
      if (!state.saves) library.append(el(document, 'p', 'card-hint', t('Looking for this game in the Library…')));
      else if (!state.saves.length) {
        library.append(el(document, 'p', 'card-hint', t`No save of this game in the Library. Download it from the PS5 first (title ${editor.titleIds.slice(0, 3).join(', ')}…).`));
      } else {
        library.append(...libraryList.view(document, state.saves, editor, save => { void decryptAndEdit(save); }));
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
          : kind === 'data….bin' ? t('Open the folder that holds the decrypted saves of the game (one folder for each slot is fine), or one data….bin file.')
          : t`Open the decrypted ${kind} file of the game, or the folder that holds it.`),
        whichFile(editor),
        el(document, 'p', 'card-hint', t('You can also choose the whole folder of your saves, or several files at once: the app shows what each one holds, and you choose.')),
        row);
      if (state.choices) local.append(choicesView());
      local.append(keepBackups());
      const credit = el(document, 'p', 'card-hint se-credit');
      const link = el(document, 'a', '', editor.upstream);
      link.href = '#';
      link.addEventListener('click', event => { event.preventDefault(); api.openLink?.(editor.upstream); });
      if (editor.notice) {
        // The words its license asks to keep as they are, with the link in them.
        const words = el(document, 'span');
        const [before, after] = editor.notice.split(editor.upstream);
        words.dataset.i18nSkip = '';
        words.append(before, link, after || '');
        credit.append(words, ' ', t('This is a modified version, not the official one: its author does not make, check or support it.'));
      } else {
        credit.append(isOurs(editor) ? t`GarlicTransfer Enhanced's own editor (${editor.license}).`
          : t`Based on the editor of ${editor.author} (${editor.license}).`, ' ', link);
      }
      if (state.needsKeys) nodes.push(keysView(editor));
      if (state.sourceError) nodes.push(el(document, 'p', 'se-error', state.sourceError));
      nodes.push(library, local, picturesView(editor), credit);
      return nodes;
    }

    // Function = Which File
    // The names of the files to open, as the game writes them, and where they are.
    function whichFile(editor) {
      const line = el(document, 'p', 'card-hint se-which');
      line.append(t('File to choose:'), ' ');
      const names = (editor.files || '').split(', ').filter(Boolean);
      names.forEach((name, index) => {
        const code = el(document, 'code', '', name);
        code.dataset.i18nSkip = '';
        line.append(...(index ? [' · '] : []), code);
      });
      if (editor.where) {
        const code = el(document, 'code', '', editor.where);
        code.dataset.i18nSkip = '';
        line.append(' — ', t('in the folder'), ' ', code);
      }
      return line;
    }

    // Function = Choices View
    // Several saves in the folder, or several files: what each one holds.
    function choicesView() {
      const box = el(document, 'div', 'se-choices');
      const good = state.choices.filter(line => !line.error);
      box.append(el(document, 'h4', '', good.length ? t('Choose the save to open') : t('No save of this game here')));
      const list = el(document, 'ul');
      state.choices.forEach((line, index) => {
        const row = el(document, 'li', line.error ? 'se-choice se-choice-wrong' : 'se-choice');
        const text = el(document, 'div', 'se-choice-text');
        const title = el(document, 'strong', '', line.error ? line.chosen.split(/[\\/]/).pop() : (line.names || []).filter(Boolean).join(', ') || line.file);
        title.dataset.i18nSkip = '';
        title.dataset.youtubePrivate = '';
        text.append(title);
        if (!line.error && index === 0 && good.length > 1 && line.time > good[1].time) text.append(' ', el(document, 'span', 'se-choice-badge', t('Most recent')));
        const place = el(document, 'span', 'se-choice-path', line.target.split(/[\\/]/).slice(-3).join(' / '));
        place.dataset.i18nSkip = '';
        place.dataset.youtubePrivate = '';
        text.append(place);
        const facts = line.error ? [t('Not this one:'), line.error] : [line.time ? new Date(line.time).toLocaleString() : '', line.size ? `${(line.size / 1024 / 1024).toFixed(line.size < 1e7 ? 2 : 0)} MB` : '', line.count > 4 ? t`${line.count} pages` : ''];
        text.append(el(document, 'small', '', facts.filter(Boolean).join(line.error ? ' ' : ' · ')));
        row.append(text);
        if (!line.error) {
          const open = button(document, t('Open'), async () => {
            onBusy(true, t('Opening the save…'));
            try { await openEditor(line.target); } finally { onBusy(false); }
          }, index ? '' : 'btn-primary');
          open.dataset.action = 'open-choice';
          row.append(open);
        }
        list.append(row);
      });
      box.append(list);
      return box;
    }

    // Function = Keep Backups
    // The same setting as in Settings: a copy of the files before each change.
    function keepBackups() {
      const label = el(document, 'label', 'checkbox se-keep');
      const box = el(document, 'input');
      box.type = 'checkbox';
      box.checked = true;
      box.dataset.keepBackups = '';
      label.append(box, ' ', t('Keep a copy of a save before it is changed'));
      return label;
    }

    // Function = Keys View
    // GTA VI encrypts its saves itself: GarlicSaves opens them, other tools (Garlic
    // SaveMgr on a jailbroken PS5) leave them closed.
    // Kakarot does the same, and its key is in the program of the PC version.
    function keysView(editor) {
      const gta = editor.id === 'gta-6';
      const box = el(document, 'section', 'card se-source se-keys');
      const choose = button(document, gta ? t('Choose the key file…') : t('Choose the program of the game…'), async () => {
        const file = await api.choose({ file: true, kind: gta ? 'gta6_save_tool.py' : 'AT-Win64-Shipping.exe' });
        if (!file) return;
        onBusy(true, t('Opening the save…'));
        try {
          await api.keys({ editor: editor.id, target: file, save: state.target });
          await openEditor(state.target);
        } catch (error) { state.keysError = error.message; render(); } finally { onBusy(false); }
      }, 'btn-primary');
      choose.dataset.action = 'choose-keys';
      const row = el(document, 'div', 'se-actions');
      row.append(choose);
      const hints = gta ? [t('Nothing is broken. A GTA VI save has two locks: the one of the PS5, and the one of the game. The tool you used opened only the first one.'),
        t`The easy way: put the encrypted save of the PS5 in the Library, then press “${t('Decrypt and edit')}”. GarlicSaves opens both locks.`,
        t('You already have a key file (gta6_save_tool.py, or a .json)? Choose it below. It stays on this computer, and this app cannot give you one.')]
        : [t('Nothing is broken: the game adds its own lock to its saves, and its key is inside the PC version of the game.'),
          t('If you own it, choose its program, AT-Win64-Shipping.exe (folder AT, Binaries, Win64). The app reads the key in it, once, and keeps it on this computer. This app cannot give you one.')];
      box.append(el(document, 'h4', '', gta ? t('This save still has the lock of GTA VI') : t('This save still has the lock of the game')), ...hints.map(hint => el(document, 'p', 'card-hint', hint)),
        ...(state.keysError ? [el(document, 'p', 'se-error', state.keysError)] : []), row);
      return box;
    }

    // Function = Item Pictures
    // The pictures of the items the player adds on this computer.
    function picturesView(editor) {
      const box = el(document, 'section', 'card se-source');
      const count = pictures.count();
      const row = el(document, 'div', 'se-actions');
      const add = button(document, t('Add pictures…'), () => { void addPictures(editor); }, '');
      add.dataset.action = 'add-pictures';
      row.append(add);
      if (count) row.append(button(document, t('Open the pictures folder'), () => { void api.showPictures({ editor: editor.id }); }, ''));
      box.append(el(document, 'h4', '', t('Item pictures')),
        el(document, 'p', 'card-hint', t('Choose a folder of images named after the items, such as “Moonlight Greatsword.png”. They are converted to small WebP files and stay on this computer.')),
        ...(count ? [el(document, 'p', 'se-done', t`${count} pictures added for this game.`)] : []), ...(state.pictureNote ? [el(document, 'p', 'card-hint', state.pictureNote)] : []), row);
      return box;
    }

    async function loadPictures(editor) {
      let found = {};
      try { found = await api.pictures?.({ editor: editor.id }) || {}; } catch { /* the drawings are used */ }
      pictures.useGame(editor.id, found);
    }

    // Function = Small Picture
    // Made smaller and converted by the browser of the app.
    async function smallPicture(data) {
      const image = new root.Image();
      image.src = data;
      await image.decode();
      const part = Math.min(1, PICTURE_SIZE / Math.max(image.naturalWidth, image.naturalHeight));
      const canvas = el(document, 'canvas');
      canvas.width = Math.max(1, Math.round(image.naturalWidth * part));
      canvas.height = Math.max(1, Math.round(image.naturalHeight * part));
      canvas.getContext('2d').drawImage(image, 0, 0, canvas.width, canvas.height);
      return canvas.toDataURL('image/webp', 0.82);
    }

    async function addPictures(editor) {
      const folder = await api.choose({ pictures: true });
      if (!folder) return;
      onBusy(true, t('Adding the pictures…'));
      let [added, skipped] = [0, 0];
      try {
        const catalog = await api.catalog({ editor: editor.id });
        const names = new Set(Object.values<any>(catalog).flat().map(entry => pictures.slug(entry.name)));
        for (const file of await api.pictureFiles({ folder })) {
          const name = pictures.slug(file.name);
          if (!names.has(name)) { skipped += 1; continue; }
          try {
            await api.savePicture({ editor: editor.id, name, data: await smallPicture(await api.readPicture({ path: file.path })) });
            added += 1;
          } catch { skipped += 1; }
        }
        state.pictureNote = skipped ? t`${added} pictures added, ${skipped} images left out: their name is not the one of an item.` : t`${added} pictures added.`;
        await loadPictures(editor);
      } catch (error) { state.pictureNote = error.message; } finally { onBusy(false); }
      if (state.view === 'source') render();
    }

    async function decryptAndEdit(save) {
      const { editor } = state;
      forgetProblem();
      render();
      onBusy(true, t('Decrypting your save…'));
      await api.note(`[${state.editor.id}] decrypting ${titleOf(save.titleId)} ${save.file} from the Library`);
      try {
        const workspace = await actions.run('save-editor-decrypt', { key: save.key });
        if (!workspace) { onBusy(false, t('The save was not decrypted. See the Library for details.')); return; }
        const folder = await api.find(workspace);
        if (state.editor !== editor) return;
        if (!folder) { onBusy(false, t('The decrypted save has no file this editor can read.')); return; }
        state.fromLibrary = true;
        await openEditor(folder);
      } finally { onBusy(false); }
    }

    async function chooseLocal(file) {
      const { editor } = state;
      const chosen = await api.choose({ file, several: file, kind: fileKind(editor) });
      const targets = [chosen].flat().filter(Boolean);
      if (!targets.length || state.editor !== editor) return;
      state.fromLibrary = false;
      state.choices = null;
      onBusy(true, t('Opening the save…'));
      try {
        const lines = await api.choices({ editor: editor.id, targets });
        if (state.editor !== editor) return;
        const good = lines.filter(line => !line.error);
        if (lines.length > 1) state.choices = lines;
        if (good.length > 1) {
          forgetProblem();
          render();
          container.querySelector('.se-choices')?.scrollIntoView?.({ block: 'center' });
          return;
        }
        await openEditor((good[0] || lines[0]).target);
      } finally { onBusy(false); }
    }

    // What a save answered belongs to its editor, and to that save: it does not
    // stay on the page of another game, nor when the next save is opened.
    function forgetProblem() {
      state.message = '';
      state.messageError = false;
      state.needsKeys = false;
      state.keysError = '';
      state.sourceError = '';
    }

    async function openEditor(target) {
      const { editor } = state;
      state.target = target;
      state.result = null;
      forgetProblem();
      try {
        const data = await api.inspect({ editor: editor.id, target });
        // The player went to another game while the save was being read.
        if (state.editor !== editor) return;
        state.data = pals.sharePals(data);
        if (state.data.target) state.target = state.data.target;
        if (state.data.needsKeys) {
          state.needsKeys = true;
          state.view = 'source';
          render();
          return;
        }
      } catch (error) {
        if (state.editor !== editor) return;
        state.view = 'source';
        state.sourceError = error.message;
        render();
        return;
      }
      // A userdata file opens its folder: show the character it holds.
      const name = String(target).split(/[\\/]/).pop();
      const named = state.data.characters.findIndex(item => item.file === name);
      // A folder opens on a slot, not on the file with the records of the game.
      state.characterIndex = named >= 0 ? named : Math.max(0, state.data.characters.findIndex(item => item.opensFirst || item.inventory.length));
      state.slotScroll = 0;
      state.catalog = null;
      if (!pictures.isFor(state.editor.id)) await loadPictures(state.editor);
      state.sheets = new Map();
      state.review = false;
      state.tab = 'character';
      state.view = 'editor';
      render();
    }

    // ── Changes of each character, with their history ──
    const characterNow = () => state.data.characters[state.characterIndex];

    function sheetOf(character) {
      if (!state.sheets.has(character.id)) state.sheets.set(character.id, { form: items.emptyForm(), past: [], future: [], typing: '', view: items.viewState() });
      return state.sheets.get(character.id);
    }

    const copy = form => JSON.parse(JSON.stringify(form));

    function remember(sheet, typing = '') {
      if (typing && sheet.typing === typing) return;
      sheet.typing = typing;
      sheet.past.push(copy(sheet.form));
      if (sheet.past.length > HISTORY) sheet.past.shift();
      sheet.future = [];
    }

    // A change that draws the tab again.
    function act(name, change) {
      const sheet = sheetOf(characterNow());
      remember(sheet);
      change(sheet.form);
      refresh();
    }

    // The same while typing: one step of the history for the whole number.
    function typed(name, change) {
      const sheet = sheetOf(characterNow());
      remember(sheet, name);
      change(sheet.form);
      drawFrame();
    }

    function travel(from, to) {
      const sheet = sheetOf(characterNow());
      if (!sheet[from].length) return;
      sheet[to].push(copy(sheet.form));
      sheet.form = sheet[from].pop();
      sheet.typing = '';
      refresh();
    }
    const undo = () => travel('past', 'future');
    const redo = () => travel('future', 'past');

    function changedCharacters() {
      return state.data.characters.filter(character => state.sheets.has(character.id) && hasChanges(collectChanges(character, state.sheets.get(character.id).form, state.data)));
    }

    // ── Editor (English, like the original editors) ──
    function tabs(character) {
      const list = [{ id: 'character', name: character.tabName || 'Character', icon: 'head' }];
      if (character.creatures) list.push({ id: 'pals', name: 'Pals', icon: 'palworld', count: character.creatures.list.length } as any);
      if (character.inventory.length) list.push({ id: 'items', name: 'Items', icon: 'bag', count: character.inventory.length } as any);
      if (character.canAdd?.length) list.push({ id: 'add', name: 'Add items', icon: 'chest' });
      if (state.data.garage) list.push({ id: 'garage', name: 'Garage', icon: 'car', count: state.data.garage.cars.length } as any);
      if (character.parking?.length) list.push({ id: 'parking', name: 'Garage', icon: 'car', count: character.parking.filter(place => place.model).length } as any);
      if (character.workshop?.length) list.push({ id: 'workshop', name: 'Workshop', icon: 'pistol', count: character.workshop.length } as any);
      if (character.map) list.push({ id: 'map', name: 'Map', icon: 'map', count: character.map.marks.length } as any);
      if (character.look) list.push({ id: 'look', name: 'Look', icon: 'head' });
      if (character.panels?.length) list.push({ id: 'world', name: character.panels.length === 1 ? character.panels[0].title : character.panelsName || 'World', icon: 'key' });
      if (state.data.tips) list.push({ id: 'tips', name: 'Tips', icon: 'book' });
      return list;
    }

    function editorView() {
      const character = characterNow();
      const wrap = el(document, 'div', 'se-editor');
      wrap.dataset.i18nSkip = '';
      parts = { wrap, hero: el(document, 'header', 'se-hero'), tabs: el(document, 'div', 'se-tabs'), notes: el(document, 'div', 'se-notes'), body: el(document, 'div', 'se-tab-body'), dock: el(document, 'footer', 'se-dock') };
      accent(wrap, state.editor.id);
      if (!tabs(character).some(tab => tab.id === state.tab)) state.tab = 'character';
      parts.tabs.setAttribute('role', 'tablist');
      if (character.otherExport) parts.notes.append(otherExportView(character.otherExport));
      for (const warning of character.warnings || []) parts.notes.append(el(document, 'p', 'se-warning', warning));
      if (state.message) parts.notes.append(el(document, 'p', state.messageError ? 'se-error' : 'se-done', state.message));
      if (state.result) parts.notes.append(resultView());
      wrap.append(parts.hero, parts.notes, parts.tabs, parts.body, parts.dock);
      drawBody();
      drawFrame();
      return [wrap];
    }

    async function leaveEditor() {
      const changed = changedCharacters();
      if (changed.length && root?.GarlicDialog?.confirm) {
        const leave = await root.GarlicDialog.confirm(t('The changes you did not save will be lost.'), { title: t('Leave the editor?'), confirmLabel: t('Leave without saving'), cancelLabel: t('Stay'), danger: true });
        if (!leave) return;
      }
      state.sheets = new Map();
      state.view = 'source';
      render();
      void refreshSaves();
    }

    function context() {
      const character = characterNow();
      const sheet = sheetOf(character);
      return { character, data: state.data, view: sheet.view, act, typed, get form() { return sheet.form; },
        loadCatalog: async () => {
          state.catalog ||= await api.catalog({ editor: state.editor.id });
          // Some items only fit one of the characters.
          const mine = state.fitting ||= new Map();
          if (mine.catalog !== state.catalog) { mine.clear(); mine.catalog = state.catalog; }
          if (!mine.has(character.id)) mine.set(character.id, Object.fromEntries(Object.entries<any>(state.catalog).map(([name, list]) => [name, list.some(one => one.for) ? list.filter(one => !one.for || one.for === character.id) : list])));
          return mine.get(character.id);
        },
        say: text => { state.message = text; state.messageError = false; render(); } };
    }

    function drawBody() {
      const build = { character: views.characterView, items: items.itemsView, add: items.addView, world: views.worldView, garage: vice.garageView, parking: five.parkingView, look: vice.lookView, map: maps.mapView, workshop: bench.workshopView, pals: pals.palsView, tips: views.tipsView }[state.tab];
      parts.content = build(document, context());
      parts.body.replaceChildren(parts.content);
      parts.wrap.dataset.tab = state.tab;
      parts.wrap.classList.toggle('se-compact', state.tab !== 'character');
    }

    function refresh() {
      if (parts.content?.redraw) parts.content.redraw(); else drawBody();
      drawFrame();
    }

    // The header, the tabs and the bar at the bottom.
    function drawFrame() {
      drawHero();
      drawTabs();
      drawDock();
    }

    function drawHero() {
      const character = characterNow();
      const { form } = sheetOf(character);
      const text = el(document, 'div', 'se-hero-text');
      const name = el(document, 'h3', 'se-hero-name', form.fields.Name ?? character.name);
      name.dataset.youtubePrivate = '';
      text.append(el(document, 'span', 'se-hero-game', state.editor.name), name);
      const facts = el(document, 'dl', 'se-facts');
      const money = character.fields.find(entry => MONEY.includes(entry.key));
      const list = [...(money ? [[money.label, Number(form.fields[money.key] ?? money.value).toLocaleString('en-US')]] : []),
        ...character.fields.filter(entry => entry.key === 'NG+' && Number(form.fields[entry.key] ?? entry.value)).map(entry => [entry.label, `+${form.fields[entry.key] ?? entry.value}`]),
        ...(character.about || [])];
      for (const [label, value] of list) {
        const fact = el(document, 'div');
        fact.append(el(document, 'dt', '', label), el(document, 'dd', '', String(value)));
        facts.append(fact);
      }
      text.append(facts);
      const level = views.levelOf(character, form);
      if (state.data.slots?.length > 1) text.append(slotsView());
      const nodes = [cover(parts.wrap, state.editor.id, 'se-cover se-hero-art'), accent(parts.wrap, state.editor.id), text, ...(level ? [views.levelRing(document, level)] : [])];
      if (state.data.characters.length > 1) nodes.push(charactersView());
      parts.hero.replaceChildren(...nodes);
    }

    // The other saves of the folder: one is open at a time.
    function slotsView() {
      const list = items.select(document, state.data.slots.map(slot => [slot.target, [slot.name, slot.title, slot.time].filter(Boolean).join(' · ')]), state.target, 'Save slot');
      list.classList.add('se-slots');
      list.dataset.youtubePrivate = '';
      list.addEventListener('change', async () => {
        const target = list.value;
        if (changedCharacters().length && root?.GarlicDialog?.confirm) {
          const leave = await root.GarlicDialog.confirm(t('The changes you did not save will be lost.'), { title: t('Open another save?'), confirmLabel: t('Open it'), cancelLabel: t('Stay'), danger: true });
          if (!leave) { list.value = state.target; return; }
        }
        const { slots } = state.data;
        onBusy(true, t('Opening the save…'));
        try { await openEditor(target); if (state.data.characters.length) { state.data.slots = slots; render(); } } finally { onBusy(false); }
      });
      return list;
    }

    function charactersView() {
      const list = el(document, 'div', 'se-characters');
      const changed = changedCharacters();
      list.setAttribute('role', 'group');
      list.setAttribute('aria-label', 'Characters');
      // Several worlds in one save: one at a time, with their names on top.
      const worlds = new Map(state.data.characters.filter(one => one.world).map(one => [one.world.id, one.world.name]));
      const here = characterNow()?.world?.id;
      if (worlds.size > 1) {
        const names = [...worlds].map(([id, name], at) => [id, `World ${at + 1} of ${worlds.size}: ${name}`]);
        const pick = items.select(document, names, here, 'World');
        pick.dataset.youtubePrivate = '';
        pick.dataset.action = 'world';
        pick.addEventListener('change', () => { state.characterIndex = state.data.characters.findIndex(one => one.world?.id === pick.value); state.slotScroll = 0; state.review = false; render(); });
        list.append(pick);
      }
      state.data.characters.forEach((character, index) => {
        if (worlds.size > 1 && character.world?.id !== here) return;
        const node = button(document, '', () => { if (index === state.characterIndex) return; state.characterIndex = index; state.review = false; render(); }, 'se-character');
        const name = el(document, 'span', '', character.name);
        name.dataset.youtubePrivate = '';
        node.append(el(document, 'small', '', character.place || (character.slot ? `Slot ${character.slot}` : character.file)), name);
        node.setAttribute('aria-pressed', String(index === state.characterIndex));
        node.classList.toggle('se-changed', changed.includes(character));
        list.append(node);
      });
      // More slots than the width: the wheel moves the row, and the open one is shown.
      list.addEventListener('wheel', event => {
        if (event.deltaX || list.scrollWidth <= list.clientWidth) return;
        list.scrollLeft += event.deltaY;
        event.preventDefault();
      }, { passive: false });
      list.addEventListener('scroll', () => { state.slotScroll = list.scrollLeft; });
      queueMicrotask(() => {
        list.scrollLeft = state.slotScroll || 0;
        const open: any = list.querySelector('[aria-pressed="true"]');
        if (open && (open.offsetLeft < list.scrollLeft || open.offsetLeft + open.offsetWidth > list.scrollLeft + list.clientWidth)) list.scrollLeft = open.offsetLeft - 40;
      });
      return list;
    }

    function drawTabs() {
      const character = characterNow();
      const { form } = sheetOf(character);
      const focused = parts.tabs.contains(document.activeElement);
      const position = parts.tabs.scrollLeft;
      parts.tabs.replaceChildren(back(leaveEditor, 'Back'), ...tabs(character).map((tab: any) => {
        const node = button(document, tab.name, () => { if (state.tab === tab.id) return; state.tab = tab.id; drawBody(); drawTabs(); }, 'se-tab', tab.icon);
        const count = tab.id === 'add' ? form.add.length : tab.count;
        if (count) node.append(el(document, 'span', tab.id === 'add' ? 'se-tab-count se-new' : 'se-tab-count', String(count)));
        node.dataset.tab = tab.id;
        node.setAttribute('role', 'tab');
        node.setAttribute('aria-selected', String(tab.id === state.tab));
        return node;
      }));
      // In a narrow window the row of tabs scrolls: the open one stays in it, whole.
      const open = parts.tabs.querySelector('[aria-selected="true"]');
      if (!open) return;
      const end = open.offsetLeft - parts.tabs.offsetLeft + open.offsetWidth - parts.tabs.clientWidth;
      parts.tabs.scrollLeft = Math.max(Math.min(position, open.offsetLeft - parts.tabs.offsetLeft), end);
      if (focused) open.focus({ preventScroll: true });
    }

    function drawDock() {
      const character = characterNow();
      const sheet = sheetOf(character);
      const lines = listChanges(character, sheet.form, state.data);
      const others = changedCharacters().filter(other => other !== character).length;
      const bar = el(document, 'div', 'se-dock-bar');
      const step = (name, sign, run, on) => {
        const node = button(document, sign, run, 'se-step');
        node.title = name;
        node.setAttribute('aria-label', name);
        node.disabled = !on;
        return node;
      };
      const review = button(document, lines.length ? `${lines.length} change${lines.length > 1 ? 's' : ''}` : 'No change yet', () => { state.review = !state.review; drawDock(); }, 'se-review');
      review.disabled = !lines.length;
      review.setAttribute('aria-expanded', String(state.review && lines.length > 0));
      const save = button(document, 'Save changes', () => saveChanges(), 'btn-primary se-save-button');
      save.dataset.action = 'save';
      save.disabled = !lines.length && !others;
      const reset = button(document, 'Undo all', () => { act('Undo all', form => { Object.assign(form, items.emptyForm()); }); });
      reset.dataset.action = 'reset';
      reset.disabled = !lines.length;
      bar.append(step('Undo (Ctrl+Z)', '↶', undo, sheet.past.length), step('Redo (Ctrl+Y)', '↷', redo, sheet.future.length), review);
      if (others) bar.append(el(document, 'span', 'se-muted', `and changes of ${others} other character${others > 1 ? 's' : ''}`));
      bar.append(el(document, 'span', 'se-space'), reset, save);
      const nodes = [bar];
      if (state.review && lines.length) {
        const list = el(document, 'ul', 'se-changes');
        for (const line of lines.slice(0, 300)) {
          const row = el(document, 'li');
          row.append(icons.icon(document, line.icon), el(document, 'span', '', line.text), Object.assign(button(document, '×', () => act('Undo', line.undo), 'se-close'), { title: 'Undo this change' }));
          list.append(row);
        }
        if (lines.length > 300) list.append(el(document, 'li', 'se-muted', `and ${lines.length - 300} more`));
        nodes.unshift(list);
      }
      const scroll = parts.dock.querySelector('.se-changes')?.scrollTop || 0;
      parts.dock.classList.toggle('se-ready', lines.length + others > 0);
      parts.dock.replaceChildren(...nodes);
      if (nodes.length > 1) nodes[0].scrollTop = scroll;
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

    async function saveChanges() {
      const changed = changedCharacters();
      if (!changed.length) { state.message = 'Nothing to save: change a value first.'; state.messageError = true; render(); return; }
      onBusy(true, 'Saving…');
      const done = { changes: [], written: [], putBack: [], kept: false };
      try {
        for (const character of changed) {
          const result = await api.apply({ editor: state.editor.id, target: state.target, changes: collectChanges(character, sheetOf(character).form, state.data) });
          done.kept ||= Boolean(result.backup);
          done.changes.push(...result.changes.map(change => (changed.length > 1 ? `${character.name}: ${change}` : change)));
          for (const key of ['written', 'putBack']) done[key] = [...new Set([...done[key], ...(result[key] || [])])];
          Object.assign(sheetOf(character), { form: items.emptyForm(), past: [], future: [], typing: '' });
          sheetOf(character).view.selected.clear();
        }
        state.message = '';
      } catch (error) {
        state.message = error.message; state.messageError = true;
      }
      try {
        if (done.changes.length) {
          state.result = done;
          state.review = false;
          if (state.fromLibrary) await actions.run('save-editor-modified');
          state.data = pals.sharePals({ slots: state.data.slots, ...await api.inspect({ editor: state.editor.id, target: state.target }), ...(state.data.slots?.length > 1 ? { slots: state.data.slots } : {}) });
          state.characterIndex = Math.min(state.characterIndex, state.data.characters.length - 1);
        }
      } catch (error) {
        state.message = error.message; state.messageError = true;
      } finally {
        onBusy(false);
        render();
        container.querySelector('.se-error, .se-result')?.scrollIntoView?.({ block: 'center' });
      }
    }

    function resultView() {
      const box = el(document, 'section', 'card se-result');
      const head = el(document, 'header', 'se-card-head');
      const close = button(document, '×', () => { state.result = null; box.remove(); }, 'se-close');
      close.title = 'Close';
      close.setAttribute('aria-label', 'Close');
      head.append(el(document, 'h4', '', `Saved: ${state.result.changes.length} change${state.result.changes.length > 1 ? 's' : ''}`), close);
      const list = el(document, 'ul');
      for (const change of state.result.changes) list.append(el(document, 'li', '', change));
      box.append(head, list, el(document, 'p', 'card-hint', `Written: ${state.result.written.join(', ')}. ${state.result.kept ? 'The files before this change are kept in the Save Editor backups.' : 'No copy of the files before this change: the backups are off in the settings.'}`));
      // From the Library, the whole save is encrypted again: nothing to sort.
      if (!state.fromLibrary && state.result.putBack?.length > 1) box.append(putBackView(state.result.putBack));
      const row = el(document, 'div', 'se-actions');
      if (state.fromLibrary) {
        row.append(button(document, 'Encrypt it in the Library', () => { void actions.run('open-library', { refresh: false }); }, 'btn-primary'));
      }
      if (state.result.kept) row.append(button(document, 'Open the backups folder', () => { void api.showBackups(); }));
      box.append(row);
      return box;
    }

    function back(onClick, label) {
      return button(document, `← ${label}`, onClick, 'link-button se-back');
    }

    // Ctrl+Z, Ctrl+Y and Ctrl+S while the editor is on the screen.
    document.addEventListener('keydown', event => {
      if (state.view !== 'editor' || !(event.ctrlKey || event.metaKey) || event.altKey || !container.isConnected || container.closest('[hidden]') || document.querySelector('dialog[open]')) return;
      const key = event.key.toLowerCase();
      const run = key === 's' ? () => saveChanges() : key === 'y' || (key === 'z' && event.shiftKey) ? redo : key === 'z' ? undo : null;
      if (!run) return;
      event.preventDefault();
      void run();
    });

    async function load() {
      try { state.catalogue = await api.list(); } catch (error) {
        container.replaceChildren(el(document, 'p', 'se-error', error.message));
        return;
      }
      render();
      void countSaves();
    }

    return { load, render, state, openEditor, openSource, refreshSaves, undo, redo };
  }

  return { createPage, collectChanges, hasChanges, listChanges, matchingSaves, fileKind, findable };
});
