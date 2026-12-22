// PS5 / Library comparison. Added by GarlicTransfer Enhanced 0.5.5 (A5).
//
// After Browse: the saves only on the PS5, only in the Library on this PC,
// and on both (same size or not), per PS5 user and game. "Download what is
// missing" ticks the saves that are only on the PS5 and downloads them.
(function (root, factory) {
  const api = factory();
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicSaveCompare = api;
})(typeof window !== 'undefined' ? window : globalThis, function () {
  'use strict';

  // Function = Key
  // A save is one game of one PS5 user.
  function key(entry) {
    return `${String(entry?.owner || '').toLowerCase()}|${String(entry?.title || '').toUpperCase()}`;
  }

  function size(entry) {
    const files = Array.isArray(entry?.files) ? entry.files : [];
    const total = files.reduce((sum, file) => sum + (Number(file?.size) || 0), 0);
    return total || Number(entry?.size) || 0;
  }

  // Function = Compare
  // ps5: the entries of Browse; library: the entries of the Library. Only
  // saves count (not apps or profiles). Sizes match when both are known and
  // equal; a save whose PS5 size is unknown counts as the same.
  function compare(ps5 = [], library = []) {
    const onPs5 = new Map(), onPc = new Map();
    for (const entry of ps5) if (entry && (entry.kind || 'save') === 'save' && entry.title) onPs5.set(key(entry), entry);
    for (const entry of library) {
      if (!entry || (entry.kind && entry.kind !== 'save') || !entry.title) continue;
      const known = onPc.get(key(entry));
      // Several copies in the Library: keep the newest.
      const newest = item => Math.max(0, ...(item.files || []).map(file => Number(file.modifiedAt) || 0));
      if (!known || newest(entry) > newest(known)) onPc.set(key(entry), entry);
    }
    const ps5Only = [], pcOnly = [], both = [];
    for (const [id, entry] of onPs5) {
      const copy = onPc.get(id);
      if (!copy) { ps5Only.push(entry); continue; }
      const a = size(entry), b = size(copy);
      both.push({ ps5: entry, pc: copy, sameSize: !a || !b || a === b });
    }
    for (const [id, entry] of onPc) if (!onPs5.has(id)) pcOnly.push(entry);
    const order = (a, b) => key(a).localeCompare(key(b));
    ps5Only.sort(order); pcOnly.sort(order); both.sort((a, b) => order(a.ps5, b.ps5));
    return { ps5Only, pcOnly, both };
  }

  return { compare, key, size };
});
