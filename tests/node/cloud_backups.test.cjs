// The "Cloud backups" card of the Library (src/enhanced/cloud_backups.ts).
const assert = require('node:assert/strict');
const test = require('node:test');
const { JSDOM } = require('jsdom');
const view = require('../../dist/ui/enhanced/cloud_backups.js');

const t = (text, ...values) => typeof text === 'string' ? text : text.reduce((all, part, index) => all + part + (values[index] ?? ''), '');
const backup = (id, title_id, created_at, more = {}) => ({ id, title_id, created_at, state: 'ready', name: `${title_id}.gsbackup`, size_bytes: 1_000_000_000, ...more });

function card(cloud, options = {}) {
  const { document } = new JSDOM('<section class="cloud-card" hidden><div class="cloud-body"></div></section>').window;
  const node = document.querySelector('section'), calls = [];
  view.render(node, cloud, { t, size: bytes => `${bytes} B`, name: title => title === 'PPSA00001' ? 'First game' : '', language: 'en', busy: false,
    onRestore: (item, title) => calls.push(['restore', item.id, title]), onDelete: item => calls.push(['delete', item.id]), onPlans: () => calls.push(['plans']), ...options });
  return { node, calls };
}

test('the card stays away without an account, and offers the plans to other accounts', () => {
  assert.equal(card(null).node.hidden, true);
  const { node, calls } = card({ write: false, backups: [] });
  assert.equal(node.hidden, false);
  node.querySelector('button').click();
  assert.deepEqual(calls, [['plans']]);
});

test('backups are listed by game, newest first, with the space they take', () => {
  const cloud = { write: true, backups: [
    backup('a', 'PPSA00001', '2026-12-20T10:00:00Z'), backup('b', 'PPSA00001', '2026-12-26T10:00:00Z'),
    backup('c', 'CUSA00002', '2026-12-25T10:00:00Z'), backup('d', 'PPSA00001', '2026-12-26T11:00:00Z', { state: 'uploading' }),
    backup('e', '', '2026-12-01T10:00:00Z', { name: 'mixed.zip' }),
  ] };
  assert.deepEqual(view.backups(cloud).map(game => [game.title, game.list.map(item => item.id)]), [['PPSA00001', ['b', 'a']], ['CUSA00002', ['c']], ['', ['e']]]);
  const { node, calls } = card(cloud);
  assert.match(node.querySelector('.cloud-space').textContent, /5\.00 of 25 GB used/);
  assert.deepEqual([...node.querySelectorAll('h4')].map(head => head.textContent), ['First game PPSA00001', 'CUSA00002', 'Other files']);
  const [restore, remove] = node.querySelectorAll('.cloud-row button');
  restore.click(); remove.click();
  assert.deepEqual(calls, [['restore', 'b', 'PPSA00001'], ['delete', 'b']]);
  // A ZIP added on the website cannot be put back by the app.
  // The page turns every button on again after a job: this row has no Restore at all.
  assert.equal([...node.querySelectorAll('.cloud-row')].at(-1).querySelectorAll('button').length, 1);
});

test('nothing starts while another job runs, and a full space shows', () => {
  const { node, calls } = card({ write: true, backups: [backup('a', 'PPSA00001', '2026-12-20T10:00:00Z', { size_bytes: 25e9 })] }, { busy: true });
  node.querySelectorAll('.cloud-row button').forEach(button => button.click());
  assert.deepEqual(calls, []);
  assert.equal(node.querySelector('.cloud-space').dataset.level, 'full');
});
