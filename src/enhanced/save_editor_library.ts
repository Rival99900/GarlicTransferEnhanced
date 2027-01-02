// Save Editor: the saves of the Library, for every game (0.6.3).
//
// A list of files named "sdimg_SAVEDATASARC0004" does not say which one to
// open, nor whose save it is. Here each account has its own part, the slots are
// in their order, and what is not a save of the player goes last.
(function (root, factory) {
  const api = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicSaveEditorLibrary = api;
})(typeof window !== 'undefined' ? window : globalThis, function (root) {
  'use strict';

  function t(value, ...values) { return root.GarlicI18n ? root.GarlicI18n.t(value, ...values) : (value.raw ? String.raw({ raw: value }, ...values) : value); }

  function el(document, tag, className = '', text = '') {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text) node.textContent = text;
    return node;
  }

  const SYSTEM = 1e6; // after every slot

  // Function = Plain Name
  // "sdimg_SAVEDATA0.zip" is the save "SAVEDATA0".
  function plainName(file) { return String(file || '').replace(/^sdimg_/i, '').replace(/\.zip$/i, ''); }

  const autosave = number => ({ name: number ? t`Autosave ${number}` : t('Autosave'), order: number ? -100 + number : -100 });
  const slot = number => ({ name: t`Slot ${number}`, order: number });

  // The games before the RE Engine keep every slot in one save.
  const everySlot = (folder): [RegExp, (found: RegExpMatchArray) => any][] => [[folder, () => ({ name: t('All slots'), order: 0 })]];

  // GTA: The Trilogy: one folder for each slot, and the ninth is the autosave.
  const trilogy = (folder): [RegExp, (found: RegExpMatchArray) => any][] => [[folder, found => (found[1] === '9' ? autosave(0) : slot(Number(found[1])))]];

  // Assassin's Creed: one folder for each slot, counted from 0.
  const anvil = (folder): [RegExp, (found: RegExpMatchArray) => any][] => [[folder, found => slot(Number(found[1]) + 1)], [/OPTIONS$|^ACLAUNCHER$/i, () => ({ other: true })]];
  const manual: [RegExp, (found: RegExpMatchArray) => any][] = [
    [/^ManualSave(\d+)$/i, found => slot(Number(found[1]))],
    [/^AutoSave(\d*)$/i, found => autosave(Number(found[1] || 0))],
    [/^QuickSave(\d*)$/i, found => ({ name: t('Quick save'), order: -50 + Number(found[1] || 0) })],
    [/^AccountSave/i, () => ({ other: true })],
  ];

  // The wraps and the banners of the last Need for Speed games are not a save.
  const wraps: [RegExp, (found: RegExpMatchArray) => any][] = [[/^(?:wraps|banners)$/i, () => ({ other: true })]];

  // Marvel's Spider-Man: a slot holds several saves, and the game counts them
  // from 0 in the first two games: i20slot0-s-manual-1, i30-slot1-game-autosave.
  const spider = (game, from): [RegExp, (found: RegExpMatchArray) => any][] => [
    [new RegExp(`^${game}-?slot(\\d+)-(?:s|game)-(autosave|manual|snapshot)-?(\\d*)$`, 'i'), found => {
      const [number, kind] = [Number(found[1]) + from, found[2].toLowerCase()];
      const save = kind === 'manual' ? t`Save ${Number(found[3] || 0) + from}` : kind === 'autosave' ? t('Autosave') : t('Checkpoint');
      return { name: `${t`Slot ${number}`} - ${save}`, order: number * 1e6 + (kind === 'manual' ? 100 : kind === 'autosave' ? 0 : 1000) + Number(found[3] || 0) };
    }],
    [new RegExp(`^${game}-.*prefs$`, 'i'), () => ({ other: true })],
  ];

  // Ghost of Tsushima and Yōtei: the slots are numbered from 1 in the menu.
  const ghost: [RegExp, (found: RegExpMatchArray) => any][] = [
    [/^(?:suckerpunch|infamouss?s)User(\d+)$/i, found => slot(Number(found[1]) + 1)],
    [/^(?:suckerpunch|infamouss?s)Auto(\d+)$/i, found => autosave(Number(found[1]) + 1)],
    [/^sce_sdmemory$/i, () => autosave(0)],
  ];

  // Dying Light: the story, then the game where you are the zombie.
  const marines: [RegExp, (found: RegExpMatchArray) => any][] = [[/^char$/i, () => ({ name: t('Marine'), order: 0 })], [/^hardcore$/i, () => ({ name: t('Hardcore marine'), order: 1 })], [/^(SharedSettings|charescrow)/i, () => ({ other: true })]];
  const coop: [RegExp, (found: RegExpMatchArray) => any][] = [
    [/^GAMESAVESaveCoop(\d+)$/i, found => slot(Number(found[1]) + 1)],
    [/^GAMESAVESaveBtz(\d+)$/i, found => ({ name: t`Be the Zombie ${Number(found[1]) + 1}`, order: 100 + Number(found[1]) })],
    [/^PROFILE$/i, () => ({ other: true })],
  ];

  // Each game names its folders its own way: [pattern, what it is]. The numbers
  // are the ones the game shows, and the ones of the editor.
  const NAMES: Record<string, [RegExp, (found: RegExpMatchArray) => any][]> = {
    'gta-6': [
      [/^SAVEDATASARC(\d+)$/i, found => slot(Number(found[1]) + 1)],
      [/^sce_sdmemory$/i, () => autosave(0)],
      [/^SAVEDATA(Player|Settings)/i, () => ({ other: true })],
    ],
    'gta-5': [
      [/^SAVEDATASGTA5(\d{4})$/i, found => (Number(found[1]) === 15 ? autosave(0) : slot(Number(found[1]) + 1))],
      [/^SAVEDATA(?!SGTA5)/i, () => ({ other: true })],
    ],
    'demons-souls': [[/^SAVEDATA(\d+)PlayerProfile(\d+)$/i, found => slot(Number(found[2]) * 100 + Number(found[1]) + 1)]],
    'phantom-blade-zero': [[/^PBZSaveGame ?(\d*)$/i, found => ({ name: t`Save ${Number(found[1] || 1)}`, order: Number(found[1] || 1) })]],
    'god-of-war-3': [
      [/^SD-(\d\d)(\d\d)(\d\d)(\d\d)(\d\d)(\d\d)$/i, found => {
        const [year, month, ...rest] = found.slice(1).map(Number);
        const time = new Date(2000 + year, month - 1, rest[0], rest[1], rest[2], rest[3]).getTime();
        return { name: t`Save of ${when(time)}`, order: -time / 1e9, dated: true };
      }],
      [/^AUTOSAVE$/i, () => ({ ...autosave(0), order: -1e6 })],
      [/^USERDATA$/i, () => ({ name: t('Records of the game'), order: SYSTEM })],
    ],
    'god-of-war-ragnarok': [[/^GOWRSAVE(\d+)$/i, found => {
      const number = Number(found[1]);
      if (number < 10) return autosave(number + 1);
      if (number < 70) return slot(number - 9);
      return { name: number === 70 ? 'Valhalla, the shore' : number === 71 ? 'Valhalla, the run' : `Valhalla ${number - 69}`, order: 1000 + number };
    }]],
    'gta-3': trilogy(/^GTA3sf(\d)$/i),
    'gta-vice-city': trilogy(/^GTAVCsf(\d)$/i),
    'gta-san-andreas': trilogy(/^GTASAsf(\d)$/i),
    'devil-may-cry-1': everySlot(/^SAVEDATA\d+$/i),
    'devil-may-cry-2': everySlot(/^SAVEDATA\d+$/i),
    'devil-may-cry-3': everySlot(/^SAVEDATA\d+$/i),
    'devil-may-cry-4': everySlot(/^SAVEDATA\d+$/i),
    'nfs-rivals': everySlot(/^[0-9a-f]{8}$/i),
    'nfs-payback': wraps,
    'nfs-heat': wraps,
    'nfs-unbound': wraps,
    'witcher-3': [
      [/^autosave/i, () => autosave(0)],
      [/^quicksave/i, () => ({ name: t('Quick save'), order: -50 })],
      [/^checkpoint/i, () => ({ name: t('Checkpoint'), order: -40 })],
    ],
    'assassins-creed-2': anvil(/^ACIIAC2(\d)$/i),
    'assassins-creed-brotherhood': anvil(/^ACBACB(\d)$/i),
    'assassins-creed-revelations': anvil(/^ACRACR(\d)$/i),
    'assassins-creed-3': anvil(/^AC3AC3(\d)$/i),
    'assassins-creed-liberation': anvil(/^ACL(\d)$/i),
    'assassins-creed-4': anvil(/^AC4AC4(\d)$/i),
    'assassins-creed-syndicate': anvil(/^AC6AC6(\d)$/i),
    'assassins-creed-odyssey': manual,
    'assassins-creed-valhalla': manual,
    'assassins-creed-mirage': manual,
    'assassins-creed-shadows': manual,
    'assassins-creed-black-flag-resynced': manual,
    wuchang: everySlot(/^gamedata$/i),
    // Two digits for the character, two for the save.
    'hogwarts-legacy': [
      [/^HL(\d\d)(\d\d)$/i, found => ({ name: t`Character ${Number(found[1]) + 1}, save ${Number(found[2])}`, order: Number(found[1]) * 100 + Number(found[2]) })],
      [/^(SaveGameList|SavedUserOptions|WBASDK)/i, () => ({ other: true })],
    ],
    'seven-days-to-die': [
      [/^World(\d+)$/i, found => ({ name: t`World ${Number(found[1]) + 1}`, order: Number(found[1]) + 1 })],
      [/^Profile$/i, () => ({ name: t('Trophies of the profile'), order: SYSTEM })],
    ],
    'palworld': [[/^SaveDataV?(\d*)$/i, found => ({ name: found[1] ? t`Save ${Number(found[1])}` : t('Save'), order: Number(found[1] || 0) })], [/^UserOption$/i, () => ({ other: true })]],
    'dragon-ball-kakarot': [
      [/^ManualSave(\d+)$/i, found => slot(Number(found[1]) + 1)],
      [/^AutoSave(\d*)$/i, found => autosave(Number(found[1] || 0))],
      [/^SystemSave/i, () => ({ other: true })],
    ],
    'immortals-fenyx-rising': manual,
    'spider-man': spider('i20', 1),
    'spider-man-miles-morales': spider('i31', 1),
    'spider-man-2': spider('i30', 0),
    'silent-hill-2': [[/^SaveGameData_?(\d+)$/i, found => slot(Number(found[1]))], [/^PersistentData$/i, () => ({ name: t('Records of the game'), order: SYSTEM })]],
    'silent-hill-f': [[/^SaveSlot(\d+)$/i, found => slot(Number(found[1]))], [/^SaveSlotSystem$/i, () => ({ name: t('Records of the game'), order: SYSTEM })]],
    'clair-obscur': [
      [/^EXPEDITION(\d+)$/i, found => slot(Number(found[1]) + 1)],
      [/^BackupEXPEDITION(\d)/i, found => ({ name: t`Copy of slot ${Number(found[1]) + 1}`, order: 1000 + Number(found[1]) })],
      [/^(SavesContainer|PlatformSaveData|SharedGameUserSettings)$/i, () => ({ other: true })],
    ],
    'ghost-of-tsushima': ghost,
    'ghost-of-yotei': ghost,
    'dying-light': coop,
    'dying-light-enhanced': coop,
    'captain-tsubasa-2': everySlot(/^GameSaveData$/i),
    'midnight-suns': [
      [/^ManualSave(\d+)Day(\d+)$/i, found => ({ name: t`Slot ${Number(found[1]) + 1}, day ${Number(found[2])}`, order: Number(found[1]) + 1 })],
      [/^AutoSave(\d*)/i, found => autosave(Number(found[1] || 0))],
      [/^(Profile|Settings|GameUserSettings)/i, () => ({ other: true })],
    ],
    satisfactory: [[/^[0-9a-f]{28,32}$/i, () => ({ name: t('World'), order: 0 })], [/^CurrentSettings/i, () => ({ other: true })]],
    'crimson-desert': [[/^slot(\d+)$/i, found => slot(Number(found[1]) + 1)], [/^lobby/i, () => ({ other: true })]],
    'rise-of-the-ronin': [[/^APP/i, () => ({ name: t('Save'), order: 0 })]],
    'detroit-become-human': [[/^Default/i, () => ({ name: t('Save'), order: 0 })]],
    'aliens-fireteam-elite': marines,
    'aliens-fireteam-elite-2': marines,
    'star-wars-galactic-racer': [[/^GriffinSave/i, () => ({ name: t('Career'), order: 0 })], [/^GriffinRun/i, () => ({ name: t('The current run'), order: 1 })], [/^GriffinScenario/i, () => ({ name: t('Scenarios'), order: 2 })]],
    'kingdom-hearts-3': [[/^kh3sv(\d+)$/i, found => slot(Number(found[1]))]],
    'dmc-definitive-edition': [[/^SAVE-DLC-(\d+)$/i, found => ({ name: t`Vergil's Downfall, slot ${Number(found[1]) + 1}`, order: 100 + Number(found[1]) })], [/^SAVE-(\d+)$/i, found => slot(Number(found[1]) + 1)]],
    'forza-horizon-5': [[/^PS5SaveDirectory(\d+)$/i, found => ({ name: t`Save ${Number(found[1]) + 1}`, order: Number(found[1]) + 1 })]],
    xenoverse: everySlot(/^CUSA\d+0$/i),
    'xenoverse-2': everySlot(/^CUSA\d+0$/i),
    'dragon-ball-fighterz': [[/^SYSTEM$/i, () => ({ name: t('Records of the game'), order: 0 })]],
    'resident-evil-0': everySlot(/^BH0HD\d+$/i),
    'resident-evil-hd': everySlot(/^SAVEDATA\d+$/i),
    'resident-evil-code-veronica': everySlot(/^SL[A-Z]{2}-\d+$/i),
    'resident-evil-4-2005': everySlot(/^SAVEDATA\d+$/i),
    'resident-evil-5': [[/^SAVEDATA\d+$/i, () => ({ name: t('Records of the game'), order: 0 })]],
    'resident-evil-6': [[/^SAVEDATA\d+$/i, () => ({ name: t('Records of the game'), order: 0 })]],
    'resident-evil': [[/^SAVESERVICE-LINE-\d+-(-?\d+)(?:Slot)?$/i, found => {
      const number = Number(found[1]);
      if (!number) return autosave(0);
      if (number > 0) return slot(number);
      return number === -1 ? { name: t('Records of the game'), order: SYSTEM } : { name: `DLC ${-number}`, order: 1000 - number };
    }]],
  };

  // Function = Save Name
  // { name, order, other }: `other` is a file of the game that is not a save.
  function nameOf(editor, file) {
    const plain = plainName(file);
    const copy = /^sce_bu_/i.test(plain);
    const real = plain.replace(/^sce_bu_/i, '');
    const id = String(editor?.id || editor || '');
    for (const [pattern, make] of NAMES[id] || (/^(?:resident-evil|onimusha-2$|monster-hunter-rise$)/.test(id) ? NAMES['resident-evil'] : [])) {
      const found = real.match(pattern);
      if (!found) continue;
      const made = make(found);
      if (made.other) return { name: real, order: SYSTEM, other: true };
      return copy ? { ...made, name: t`${made.name} (backup of the PS5)`, order: made.order + 0.5 } : made;
    }
    if (/settings|options|preferences|config/i.test(real)) return { name: real, order: SYSTEM, other: true };
    // One file for every slot (memory.dat).
    if (/^sce_sdmemory\d*$/i.test(real)) return { name: t('All slots'), order: 0 };
    return { name: real, order: SYSTEM / 2 };
  }

  // Function = Group Saves
  // One group for each account: the ones with a name first, LocalFolder last.
  function group(saves, editor) {
    const accounts = new Map();
    for (const save of saves) {
      const id = String(save.owner || '').toLowerCase();
      if (!accounts.has(id)) accounts.set(id, { id, name: save.ownerName && save.ownerName.toLowerCase() !== id ? save.ownerName : '', saves: [], others: [] });
      const row = { ...save, ...nameOf(editor, save.file) };
      accounts.get(id)[row.other ? 'others' : 'saves'].push(row);
    }
    const sort = (a, b) => String(a.titleId).localeCompare(String(b.titleId)) || a.order - b.order
      || a.name.localeCompare(b.name, undefined, { numeric: true }) || (b.modifiedAt || 0) - (a.modifiedAt || 0);
    for (const account of accounts.values()) { account.saves.sort(sort); account.others.sort(sort); }
    const rank = account => (account.id === 'localfolder' ? 2 : account.name ? 0 : 1);
    return [...accounts.values()].sort((a, b) => rank(a) - rank(b) || (a.name || a.id).localeCompare(b.name || b.id, undefined, { sensitivity: 'base' }));
  }

  function when(time) {
    const date = new Date(Number(time));
    if (!(Number(time) > 0) || Number.isNaN(date.getTime())) return '';
    try { return new Intl.DateTimeFormat(root.document?.documentElement?.lang || undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(date); } catch { return date.toLocaleString(); }
  }

  function sizeOf(bytes) {
    const size = Number(bytes) || 0;
    if (!size) return '';
    return size >= 0x100000 ? `${(size / 0x100000).toFixed(1)} MiB` : `${Math.max(1, Math.round(size / 1024))} KiB`;
  }

  // Function = Account Title
  // Whose saves these are. The text of a name is hidden in Privacy mode, and
  // "Account 2" stays, so two accounts are never mixed up.
  function heading(document, account, number) {
    const head = el(document, 'header', 'se-account');
    const local = account.id === 'localfolder';
    const shown = local ? 'LocalFolder' : account.name || t`Account ${number}`;
    const badge = el(document, 'span', 'se-account-badge', local ? '⌂' : String(number));
    badge.setAttribute('aria-hidden', 'true');
    const text = el(document, 'span', 'se-account-text');
    const name = el(document, 'strong', 'se-account-name', shown);
    const id = el(document, 'span', 'se-account-id', local ? t('Saves you copied into this folder') : account.id);
    if (!local) {
      if (account.name) name.dataset.youtubePrivate = '';
      id.dataset.youtubePrivate = '';
      id.dataset.i18nSkip = '';
      name.dataset.i18nSkip = '';
    }
    text.append(name, id);
    head.append(badge, text, el(document, 'span', 'se-account-count', t`${account.saves.length} save(s)`));
    return head;
  }

  // Function = Save Row
  function row(document, save, { titles, local, open }) {
    const item = el(document, 'li', 'se-save');
    item.dataset.file = save.file;
    const text = el(document, 'span', 'se-save-text');
    const name = el(document, 'strong', 'se-save-name', save.name);
    name.dataset.i18nSkip = '';
    name.title = save.file;
    const folder = String(save.entryId || '').split('/').slice(1, -1).join('/');
    const facts = [save.dated ? sizeOf(save.size) : when(save.modifiedAt) || sizeOf(save.size), titles > 1 ? String(save.titleId || '') : '', local ? folder : ''].filter(Boolean);
    const meta = el(document, 'span', 'se-save-meta', facts.join(' · '));
    meta.dataset.i18nSkip = '';
    text.append(name, meta);
    const button = el(document, 'button', 'btn-primary', t('Decrypt and edit'));
    button.type = 'button';
    button.addEventListener('click', () => open(save));
    item.append(text, button);
    return item;
  }

  // Function = Library List
  function view(document, saves, editor, open) {
    const groups = group(saves, editor);
    const titles = new Set(saves.map(save => String(save.titleId || ''))).size;
    let number = 0;
    return groups.map(account => {
      const local = account.id === 'localfolder';
      const part = el(document, 'section', 'se-account-part');
      part.dataset.owner = account.id;
      const list = rows => {
        const box = el(document, 'ul', 'se-saves');
        box.append(...rows.map(save => row(document, save, { titles, local, open })));
        return box;
      };
      part.append(heading(document, account, local ? 0 : ++number));
      if (account.saves.length) part.append(list(account.saves));
      if (account.others.length) {
        const more = el(document, 'details', 'se-others');
        more.append(el(document, 'summary', '', t`Settings and profile of the game (${account.others.length})`),
          el(document, 'p', 'card-hint', t('These files hold no character: the editor has nothing to change in them.')), list(account.others));
        part.append(more);
      }
      return part;
    });
  }

  return { nameOf, group, view, plainName };
});
