// Notes and favourites per save. Added by GarlicTransfer Enhanced 0.5.0.
//
// A free label ("before the boss", "100 %") and a star for each save of the
// Library, kept on this PC (localStorage, gte.saveNotes). The Library search
// also finds the label, and "Favourites only" keeps the starred saves.
(function (root, factory) {
  const api = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicSaveNotes = api;
})(typeof window !== 'undefined' ? window : globalThis, function (root) {
  'use strict';

  const STORAGE_KEY = 'gte.saveNotes';
  const NOTE_LIMIT = 120;

  // Function = Save Key
  // Title, entry and file name: the same save keeps its note after a refresh.
  function saveKey(save) {
    const entry = save?.entry || {};
    return [entry.title || '', entry.id || '', save?.file?.file || ''].join('|');
  }

  function readAll(storage = root.localStorage) {
    try {
      const data = JSON.parse(storage?.getItem(STORAGE_KEY) || '{}');
      return data && typeof data === 'object' && !Array.isArray(data) ? data : {};
    } catch {
      return {};
    }
  }

  function get(save, storage) {
    const item = readAll(storage)[saveKey(save)];
    return { star: item?.star === true, note: typeof item?.note === 'string' ? item.note : '' };
  }

  // Function = Set
  // An empty note without a star removes the entry.
  function set(save, { star, note }, storage = root.localStorage) {
    const all = readAll(storage);
    const key = saveKey(save);
    const clean = String(note || '').replace(/\s+/g, ' ').trim().slice(0, NOTE_LIMIT);
    if (!star && !clean) delete all[key];
    else all[key] = { star: star === true, note: clean };
    try { storage?.setItem(STORAGE_KEY, JSON.stringify(all)); } catch { /* private window: not kept */ }
    return get(save, storage);
  }

  // Function = Filter
  // Keeps the saves whose note matches the query (or every save when the
  // query is empty), and only starred saves when `favourites` is set.
  function filter(saves, { query = '', favourites = false, alsoMatches = () => false } = {}, storage) {
    const all = readAll(storage);
    const words = String(query).toLowerCase().trim();
    return saves.filter(save => {
      const item = all[saveKey(save)];
      if (favourites && item?.star !== true) return false;
      if (!words) return true;
      return alsoMatches(save) || String(item?.note || '').toLowerCase().includes(words);
    });
  }

  return { saveKey, get, set, filter, NOTE_LIMIT };
});
