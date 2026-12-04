const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const { PROJECT, SUPPORT_LINKS, supportLink, aboutInfo, publicSupportLinks } = require('../../electron/enhanced/project.cjs');

test('support links are a fixed list of https pages', () => {
  assert.ok(SUPPORT_LINKS.length >= 3);
  for (const link of SUPPORT_LINKS) {
    assert.equal(new URL(link.url).protocol, 'https:', link.id);
    assert.equal(supportLink(link.id), link);
  }
  assert.equal(supportLink('https://evil.example'), null);
  assert.equal(supportLink('constructor'), null);
  assert.ok(SUPPORT_LINKS.some(link => link.url === 'https://ko-fi.com/rival960'));
  assert.ok(SUPPORT_LINKS.some(link => link.url === 'https://ko-fi.com/earthonion'));
});

test('the renderer never receives support URLs', () => {
  for (const link of publicSupportLinks()) assert.deepEqual(Object.keys(link).sort(), ['detail', 'id', 'label']);
});

test('about information names the fork and its upstream base', () => {
  assert.deepEqual(aboutInfo('0.1.0'), {
    displayName: 'GarlicTransfer Enhanced',
    version: '0.1.0',
    upstreamRepository: 'earthonion/GarlicTransfer',
    upstreamVersion: PROJECT.upstreamVersion,
    updateRepository: 'Rival99900/GarlicTransferEnhanced',
  });
});

test('settings support card renders buttons that open links by id', async () => {
  const dom = new JSDOM(`<div id="supportLinks"></div><p id="supportStatus"></p><p id="aboutLine"></p>`);
  const opened = [];
  const api = {
    supportLinks: async () => publicSupportLinks(),
    about: async () => aboutInfo('0.1.0'),
    openSupport: async id => { opened.push(id); if (id === 'repository') throw new Error('blocked'); },
  };
  global.window = dom.window;
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    assert.equal(await ui.renderSupport(api), true);
    const buttons = [...dom.window.document.querySelectorAll('.support-link')];
    assert.equal(buttons.length, SUPPORT_LINKS.length);
    assert.match(dom.window.document.getElementById('aboutLine').textContent, /based on GarlicTransfer .* by earthonion/);
    buttons[0].click();
    buttons.at(-1).click();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.deepEqual(opened, ['rival960', 'repository']);
    assert.match(dom.window.document.getElementById('supportStatus').textContent, /Could not open the link: blocked/);
  } finally {
    delete global.window;
  }
});

test('the default save library folder is named after the product', () => {
  const source = require('node:fs').readFileSync(require.resolve('../../electron/paths.cjs'), 'utf8');
  assert.match(source, new RegExp(`const LIBRARY_FOLDER = '${PROJECT.productName}';`));
});
