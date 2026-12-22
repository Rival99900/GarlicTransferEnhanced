// Monster Hunter Wilds inventory panel in the save editor, from upstream PR
// #73 (earthonion/GarlicTransfer), without the Ollama assistant. Read-only:
// item names and amounts in the Item Box, the pouches and the loadouts.
(() => {
  const uiText = (source, ...values) => window.GarlicI18n?.t ? window.GarlicI18n.t(source, ...values)
    : typeof source === 'string' ? source : source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '');
  const inventory = document.getElementById('wildsInventoryPanel');
  const search = document.getElementById('wildsInventorySearch');
  const table = document.getElementById('wildsInventoryRows');
  const status = document.getElementById('wildsInventoryStatus');
  if (!inventory || !search || !table || !status) return;
  let selected, pendingInventory, rows;
  // Location names from the reader, translated for display.
  const place = location => {
    const loadout = /^Loadout (\d+)(?: · (.+))?$/.exec(location);
    if (loadout) return loadout[2] ? uiText`Loadout ${loadout[1]} · ${loadout[2]}` : uiText`Loadout ${loadout[1]}`;
    return { 'Item Box': uiText('Item Box'), 'Item Pouch': uiText('Item Pouch'), 'Ammo Pouch': uiText('Ammo Pouch') }[location] || location;
  };

  function renderRows() {
    if (!rows) return;
    const query = search.value.trim().toLowerCase();
    const visible = rows.filter(row => !query || row.item.toLowerCase().includes(query)
      || place(row.location).toLowerCase().includes(query) || String(row.id) === query);
    const fragment = document.createDocumentFragment();
    for (const row of visible) {
      const tr = document.createElement('tr');
      for (const value of [row.item, row.amount, place(row.location), row.hunter, row.slot, row.id]) {
        const cell = document.createElement('td');
        cell.textContent = value;
        tr.append(cell);
      }
      fragment.append(tr);
    }
    table.replaceChildren(fragment);
    status.textContent = uiText`${visible.length} of ${rows.length} item stacks`;
  }

  search.addEventListener('input', renderRows);
  inventory.addEventListener('toggle', async () => {
    if (!inventory.open || !selected || rows || pendingInventory) return;
    const request = pendingInventory = {};
    status.textContent = uiText('Reading the inventory…');
    try {
      const result = await window.saveEditor.wildsInventory(selected);
      if (pendingInventory !== request) return;
      rows = result.sort((a, b) => a.item.localeCompare(b.item));
      renderRows();
    } catch (error) {
      if (pendingInventory === request) {
        const message = window.GarlicBackendText ? window.GarlicBackendText.clean(error.message) : error.message;
        status.textContent = uiText`Could not read the inventory: ${message}`;
      }
    } finally {
      if (pendingInventory === request) pendingInventory = null;
    }
  });

  window.SaveInspector = {
    setFile(file) {
      if (file && selected?.root === file.root && selected?.path === file.path) return;
      selected = file;
      pendingInventory = rows = null;
      inventory.open = false;
      inventory.hidden = !file || !/(^|[\\/])data001slot\.bin$/i.test(file.path);
      status.textContent = search.value = '';
      table.replaceChildren();
    },
  };
})();
