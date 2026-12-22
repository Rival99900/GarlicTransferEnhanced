// GarlicTransfer Enhanced: your own name and color for each PS5, so two or
// more consoles are easy to tell apart (Console page, sidebar, History).
// Kept in this window's storage (gte.consoleLabels), keyed by Console ID, and
// carried by the settings export.
(function (root, build) {
  const api = build();
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicConsoleLabels = api;
})(typeof window === 'object' ? window : globalThis, function build() {
  const KEY = 'gte.consoleLabels';
  const COLORS = ['#3e9df5', '#46a758', '#f5a524', '#e5484d', '#8e4ec6', '#e93d82', '#12a594', '#8b8d98'];
  const MAX_NAME = 40;
  const ID = /^[0-9A-F]{12}$/;

  function cleanName(value) {
    return String(value ?? '').replace(/[\x00-\x1f\x7f-\x9f]/g, '').trim().slice(0, MAX_NAME);
  }
  function cleanColor(value) {
    const color = String(value ?? '').toLowerCase();
    return COLORS.includes(color) ? color : '';
  }

  // Function = Load Labels
  function load(storage) {
    let data: any = {};
    try { data = JSON.parse(storage?.getItem(KEY) || '{}'); } catch { data = {}; }
    const labels: any = {};
    if (!data || typeof data !== 'object' || Array.isArray(data)) return labels;
    for (const [id, value] of Object.entries<any>(data)) {
      const hostId = String(id).toUpperCase();
      if (!ID.test(hostId) || !value || typeof value !== 'object') continue;
      const name = cleanName(value.name), color = cleanColor(value.color);
      if (name || color) labels[hostId] = { name, color };
    }
    return labels;
  }

  // Function = Save Label
  // An empty name and no color removes the label.
  function set(storage, hostId, { name = '', color = '' }: any = {}) {
    const id = String(hostId || '').toUpperCase();
    if (!ID.test(id)) throw new Error('This PS5 has no Console ID yet. Find PlayStations again.');
    const labels = load(storage);
    const label = { name: cleanName(name), color: cleanColor(color) };
    if (label.name || label.color) labels[id] = label;
    else delete labels[id];
    try { storage?.setItem(KEY, JSON.stringify(labels)); } catch { /* private storage unavailable */ }
    return labels[id] || null;
  }

  // Function = Apply Labels
  // Same consoles with your name (the PS5's own name stays in originalName)
  // and color. Consoles without a label keep their own name.
  function apply(consoles, labels) {
    return (Array.isArray(consoles) ? consoles : []).map(console => {
      const originalName = console.originalName || console.name;
      const label = labels[String(console.hostId || '').toUpperCase()];
      const next = { ...console, originalName, name: label?.name || originalName };
      if (label?.color) next.color = label.color; else delete next.color;
      return next;
    });
  }

  return { KEY, COLORS, MAX_NAME, load, set, apply, cleanName };
});
