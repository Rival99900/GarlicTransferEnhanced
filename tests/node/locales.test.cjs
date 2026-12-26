const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { allKeys } = require('../../scripts/i18n-keys.cjs');

const root = path.join(__dirname, '../..');
const localesDir = path.join(root, 'dist', 'ui', 'locales');
const source = JSON.parse(fs.readFileSync(path.join(root, 'src', 'locales', 'source.json'), 'utf8'));

// Every language file on disk, without add-ons and helpers.
const localeFiles = fs.readdirSync(localesDir)
  .filter(name => name.endsWith('.js') && !name.endsWith('.enhanced.js'))
  .sort();

// Load a locale file in isolation and return its merged catalog.
function loadCatalog(code) {
  const catalogs = {};
  const fake = {
    // Generated locales pass a function so only the language in use builds its table.
    register(locale, name, messages) { catalogs[locale] = { name, messages: { ...(typeof messages === 'function' ? messages() : messages) } }; },
    extend(locale, messages) { Object.assign(catalogs[locale].messages, messages); return true; },
  };
  const run = file => {
    const text = fs.readFileSync(path.join(localesDir, file), 'utf8');
    new Function('globalThis', 'module', 'require', text)({ GarlicI18n: fake }, undefined, undefined);
  };
  run(`${code}.js`);
  if (fs.existsSync(path.join(localesDir, `${code}.enhanced.js`))) run(`${code}.enhanced.js`);
  return catalogs[code];
}

const placeholders = text => (text.match(/\{\d+\}/g) || []).sort().join(',');

test('the source text list matches the text the interface uses', () => {
  assert.deepEqual(source, allKeys());
});

test('the interface offers at least 25 languages', () => {
  // English is built in; every file adds one language.
  assert.ok(localeFiles.length + 1 >= 25, `only ${localeFiles.length + 1} languages`);
});

for (const file of localeFiles) {
  const code = file.replace(/\.js$/, '');
  test(`${code} translates every interface text with the same placeholders`, () => {
    const catalog = loadCatalog(code);
    assert.ok(catalog, `${file} does not register ${code}`);
    assert.ok(catalog.name && catalog.name !== code, `${code} needs a native name`);
    const missing = source.filter(key => !Object.hasOwn(catalog.messages, key));
    assert.deepEqual(missing, [], `${code} is missing ${missing.length} texts`);
    for (const key of source) {
      const value = catalog.messages[key];
      assert.equal(typeof value, 'string', `${code}: ${key}`);
      assert.notEqual(value.trim(), '', `${code}: empty text for ${key}`);
      assert.equal(placeholders(value), placeholders(key), `${code}: placeholders differ for ${key}`);
    }
  });
}

test('Traditional Chinese has no simplified characters left', () => {
  const table = fs.readFileSync(path.join(root, 'scripts', 'i18n-s2t.cjs'), 'utf8').match(/const pairs='([^']*)'/)[1];
  const simplified = new Set(table.split(' ').map(pair => [...pair]).filter(([from, to]) => from !== to).map(([from]) => from));
  const android = fs.readFileSync(path.join(root, 'android', 'app', 'src', 'main', 'res', 'values-zh-rTW', 'strings.xml'), 'utf8');
  const left = [...Object.values(loadCatalog('zh-TW').messages).join('') + android].filter(char => simplified.has(char));
  assert.deepEqual([...new Set(left)], []);
});

test('the window loads every language file', () => {
  const html = fs.readFileSync(path.join(root, 'dist', 'ui', 'index.html'), 'utf8');
  const addOns = fs.readdirSync(localesDir).filter(name => name.endsWith('.enhanced.js'));
  for (const file of [...localeFiles, ...addOns]) {
    assert.ok(html.includes(`<script src="locales/${file}"></script>`), `index.html does not load ${file}`);
  }
  // A base catalog must be registered before its add-on extends it.
  assert.ok(html.indexOf('locales/zh-CN.js') < html.indexOf('locales/zh-CN.enhanced.js'));
});

test('system languages pick the closest interface language', () => {
  const i18n = require('../../dist/ui/i18n.js');
  require('../../scripts/locales.cjs');
  const cases = {
    'fr-CA': 'fr', 'de-AT': 'de', 'pt-BR': 'pt-BR', 'pt-PT': 'pt-PT', 'es-419': 'es',
    'zh-HK': 'zh-TW', 'zh-Hant-TW': 'zh-TW', 'zh-SG': 'zh-CN', no: 'nb', 'nn-NO': 'nb',
    'in-ID': 'id', 'ja-JP': 'ja', 'ko-KR': 'ko', 'xx-YY': 'en',
  };
  for (const [system, expected] of Object.entries(cases)) {
    assert.equal(i18n.resolve('auto', [system]), expected, system);
  }
});
