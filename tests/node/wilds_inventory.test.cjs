// Upstream PR #73 (earthonion/GarlicTransfer): Monster Hunter Wilds inventory.
const assert = require('node:assert/strict');
const test = require('node:test');
const { deflateRawSync } = require('node:zlib');
const { readWildsInventory } = require('../../electron/wilds_inventory.cjs');

test('Wilds inventory decodes separate stacks and ignores slot padding', async () => {
  const stack = [2, 0xc344ffc4, 0xddf90b11, 6, 2, 0xffff0003, 0x620075e0, 5, 2, 0xbeef0009];
  const array = (field, entries) => [field, 0xffffffff, 17, 8, entries.length, 1, ...entries.flat()];
  const words = [0, 3, 0x827fccdc, 118, 0xd32f821c, 0x69dbae94, 4, 1, 1,
    0xa616d4d9, 17, 16, 0xa1d55147,
    ...array(0xf60b0dac, [stack]), ...array(0xf029351c, []), ...array(0xc86b01b6, [stack]), ...Array(10).fill(0)];
  const raw = Buffer.alloc(words.length * 4);
  words.forEach((word, index) => raw.writeUInt32LE(word, index * 4));
  const payload = deflateRawSync(raw);
  const header = Buffer.alloc(40);
  header.write('DSSS');
  header.writeUInt32LE(2, 4);
  header.writeUInt32LE(8, 8);
  header.writeUInt32LE(payload.length, 28);
  header.writeBigUInt64LE(BigInt(raw.length), 32);
  const rows = await readWildsInventory(Buffer.concat([header, payload]));
  assert.deepEqual(rows.map(({ location, item, amount }) => [location, item, amount]), [
    ['Item Pouch', 'Mega Potion', 9], ['Item Box', 'Mega Potion', 9],
  ]);
  await assert.rejects(readWildsInventory(Buffer.alloc(20)), /supported/);
});

test('the inventory panel shows for data001Slot.bin only and filters the rows', async () => {
  const fs = require('node:fs');
  const path = require('node:path');
  const { JSDOM } = require('jsdom');
  const dom = new JSDOM(`<details id="wildsInventoryPanel" hidden><summary>Inventory</summary></details>
    <input id="wildsInventorySearch"><p id="wildsInventoryStatus"></p><table><tbody id="wildsInventoryRows"></tbody></table>`, { url: 'http://localhost/', runScripts: 'outside-only' });
  const { window } = dom;
  try {
    const requests = [];
    window.saveEditor = { wildsInventory: async file => { requests.push(file.path); return [
      { hunter: 1, location: 'Item Box', slot: 1, id: 3, item: 'Mega Potion', amount: 9 },
      { hunter: 1, location: 'Loadout 2 · Hunt', slot: 4, id: 7, item: 'Antidote', amount: 2 },
    ]; } };
    window.eval(fs.readFileSync(path.join(__dirname, '../../electron/save_inspector.js'), 'utf8'));
    const panel = window.document.getElementById('wildsInventoryPanel');
    window.SaveInspector.setFile({ root: '/w', path: 'savedata/other.bin' });
    assert.equal(panel.hidden, true);
    window.SaveInspector.setFile({ root: '/w', path: 'savedata\\data001Slot.bin' });
    assert.equal(panel.hidden, false);
    panel.open = true;
    panel.dispatchEvent(new window.Event('toggle'));
    await new Promise(resolve => setImmediate(resolve));
    const rows = () => [...window.document.querySelectorAll('#wildsInventoryRows tr')].map(row => row.cells[0].textContent);
    assert.deepEqual(rows(), ['Antidote', 'Mega Potion']);
    assert.equal(window.document.querySelectorAll('#wildsInventoryRows tr')[0].cells[2].textContent, 'Loadout 2 · Hunt');
    const search = window.document.getElementById('wildsInventorySearch');
    search.value = 'box';
    search.dispatchEvent(new window.Event('input'));
    assert.deepEqual(rows(), ['Mega Potion']);
    assert.equal(window.document.getElementById('wildsInventoryStatus').textContent, '1 of 2 item stacks');
    assert.deepEqual(requests, ['savedata\\data001Slot.bin']);
  } finally {
    dom.window.close();
  }
});
