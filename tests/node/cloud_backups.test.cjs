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
    onRestore: (item, title) => calls.push(['restore', item.id, title]), onDelete: item => calls.push(['delete', item.id]), onPlans: () => calls.push(['plans']),
    onDownload: item => calls.push(['download', item.id]), onUpload: ids => calls.push(['upload', ids]), onSignIn: () => calls.push(['signIn']), ...options });
  return { node, calls };
}

test('the card is always there, and says what is missing', () => {
  for (const [cloud, words, step] of [
    [null, /Checking/, null], [{ state: 'signedOut' }, /Sign in/, 'signIn'], [{ state: 'missing' }, /no cloud space/, 'plans'],
    [{ state: 'refused', error: 'This key is in use by another installation' }, /refused the key.*in use by another/, 'signIn'],
    [{ state: 'failed', error: 'Could not reach GarlicSaves.' }, /did not answer.*Could not reach/, null],
    [{ state: 'otherServer' }, /only work with garlicsaves\.com/, null], [{ state: 'ok', write: false, backups: [] }, /25 GB/, 'plans'],
  ]) {
    const { node, calls } = card(cloud);
    assert.match(node.textContent, words);
    node.querySelectorAll('.cloud-body button').forEach(button => button.click());
    assert.deepEqual(calls, step ? [[step]] : []);
  }
});

test('the games of this PC are listed by account, like on the Upload page', () => {
  const games = [{ id: 'one', label: 'First game - PPSA00001', account: 'Someone', size: 2000 }, { id: 'two', label: 'CUSA00002' }, { id: 'three', label: 'CUSA00003', account: 'Someone' }];
  const { node, calls } = card({ state: 'ok', write: true, backups: [] }, { games });
  const list = node.querySelector('select'), [send, all] = node.querySelectorAll('.cloud-send button');
  assert.deepEqual([...list.querySelectorAll('optgroup')].map(group => [group.label, [...group.children].map(option => option.textContent)]),
    [['Someone (2)', ['First game - PPSA00001 · 2000 B', 'CUSA00003']], ['This PC (1)', ['CUSA00002']]]);
  send.click(); // nothing is chosen yet
  for (const option of list.options) option.selected = option.value !== 'one';
  send.click();
  all.click();
  assert.deepEqual(calls, [['upload', ['three', 'two']], ['upload', ['one', 'two', 'three']]]);
});

test('a member without the cloud knows which plans have it', () => {
  // GarlicSaves says it (`write`): a commercial subscription is "monthly" too, without the cloud.
  const refused = membership => card({ state: 'ok', write: false, backups: [], membership }).node.textContent;
  assert.match(refused({ state: 'active', plan: 'monthly' }), /this plan has no cloud backups/);
  assert.doesNotMatch(refused({ state: 'none' }), /this plan has no cloud backups/);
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
  assert.deepEqual([...node.querySelectorAll('h4')].map(head => head.textContent), ['First game - PPSA00001 (2)', 'CUSA00002 (1)', 'Other files (1)']);
  const [restore, download, remove] = node.querySelectorAll('.cloud-row button');
  restore.click(); download.click(); remove.click();
  assert.deepEqual(calls, [['restore', 'b', 'PPSA00001'], ['download', 'b'], ['delete', 'b']]);
  // A ZIP added on the website cannot be put back by the app.
  // The page turns every button on again after a job: this row has no Restore at all.
  assert.equal([...node.querySelectorAll('.cloud-row')].at(-1).querySelectorAll('button').length, 2);
});

test('nothing starts while another job runs, and a full space shows', () => {
  const { node, calls } = card({ write: true, backups: [backup('a', 'PPSA00001', '2026-12-20T10:00:00Z', { size_bytes: 25e9 })] }, { busy: true });
  node.querySelectorAll('.cloud-row button').forEach(button => button.click());
  assert.deepEqual(calls, []);
  assert.equal(node.querySelector('.cloud-space').dataset.level, 'full');
});
