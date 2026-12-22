#!/usr/bin/env node
// Lists every English interface text that can be translated.
//
//   node scripts/i18n-keys.cjs            → prints the keys as JSON
//   node scripts/i18n-keys.cjs --write    → updates src/locales/source.json
//
// Keys come from three places:
// - the initial HTML (text and placeholder/title/aria-label/alt, the same
//   rules as i18n.js localizeDocument),
// - calls in the code: uiText('…'), uiText`…${x}…`, t('…'), i18n.t(…),
//   translate(…), GarlicI18n.t(…),
// - texts that reach uiText() through a variable (backend status lines, for
//   example): the upstream Chinese catalog lists those.
const fs = require('node:fs');
const path = require('node:path');
const espree = require('espree');
const { transformSync } = require('esbuild');
const { JSDOM } = require('jsdom');

const root = path.resolve(__dirname, '..');
const page = path.join(root, 'src');
const TRANSLATORS = new Set(['uiText', 't', 'translate']);

// Function = HTML Keys
function htmlKeys() {
  const html = fs.readFileSync(path.join(page, 'index.html'), 'utf8').replace(/<script[^>]*><\/script>/g, '');
  const { document, NodeFilter } = new JSDOM(html).window;
  const keys = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    if (node.parentElement.closest('script, style, textarea, [data-i18n-skip]')) continue;
    const source = node.nodeValue.trim();
    if (source) keys.push(source);
  }
  const attrs = ['placeholder', 'title', 'aria-label', 'alt'];
  for (const element of document.querySelectorAll(attrs.map(attr => `[${attr}]`).join(','))) {
    if (element.closest('[data-i18n-skip]')) continue;
    for (const attr of attrs) if (element.hasAttribute(attr) && element.getAttribute(attr).trim()) keys.push(element.getAttribute(attr));
  }
  return keys;
}

function calleeName(node) {
  if (node.type === 'Identifier') return node.name;
  if (node.type === 'MemberExpression' && !node.computed && node.property.type === 'Identifier') {
    const object = node.object.type === 'Identifier' ? node.object.name
      : node.object.type === 'MemberExpression' && node.object.property.type === 'Identifier' ? node.object.property.name : '';
    if (node.property.name === 't' && ['i18n', 'GarlicI18n'].includes(object)) return 't';
  }
  return '';
}

function templateKey(quasi) {
  return quasi.quasis.map((part, index) => (index ? `{${index - 1}}` : '') + part.value.cooked).join('');
}

// Function = Code Keys
function codeKeys(file) {
  const text = fs.readFileSync(file, 'utf8');
  const source = file.endsWith('.ts') ? transformSync(text, { loader: 'ts', target: 'es2022' }).code : text;
  let ast;
  try {
    ast = espree.parse(source, { ecmaVersion: 2023, sourceType: 'module' });
  } catch {
    return [];
  }
  const keys = [];
  (function walk(node) {
    if (!node || typeof node.type !== 'string') return;
    if (node.type === 'CallExpression' && TRANSLATORS.has(calleeName(node.callee))) {
      const [first] = node.arguments;
      if (first?.type === 'Literal' && typeof first.value === 'string' && first.value.trim()) keys.push(first.value);
      if (first?.type === 'TemplateLiteral' && !first.expressions.length) keys.push(templateKey(first));
    }
    if (node.type === 'TaggedTemplateExpression' && TRANSLATORS.has(calleeName(node.tag))) keys.push(templateKey(node.quasi));
    for (const value of Object.values(node)) {
      if (Array.isArray(value)) value.forEach(walk);
      else if (value && typeof value === 'object') walk(value);
    }
  })(ast);
  return keys;
}

// Function = Upstream Catalog Keys
function upstreamCatalogKeys() {
  const messages = {};
  const i18n = { register: (_locale, _name, catalog) => Object.assign(messages, catalog), extend: () => true };
  new Function('module', 'require', 'globalThis', fs.readFileSync(path.join(page, 'locales', 'zh-CN.ts'), 'utf8'))(
    { exports: {} }, () => i18n, { GarlicI18n: i18n });
  return Object.keys(messages);
}

// Catalog texts that GarlicTransfer Enhanced replaced; they are no longer shown.
// The texts of the backend itself: t("…") in the Rust sources, the labels of
// the support card (core/src/project.rs), and every text already translated
// (the results of the network check are sent to the page, translated there).
function rustKeys(known, folder = path.join(root, 'src-tauri')) {
  return fs.readdirSync(folder, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1)).flatMap(entry => {
    const full = path.join(folder, entry.name);
    if (entry.isDirectory()) return ['target', 'gen'].includes(entry.name) ? [] : rustKeys(known, full);
    if (!entry.name.endsWith('.rs')) return [];
    const literals = [...fs.readFileSync(full, 'utf8').matchAll(/(\bt\()?"((?:[^"\\]|\\[^])*)"/g)];
    return literals.map(match => ({ called: Boolean(match[1]), text: match[2].replace(/\\\n\s*/g, '').replace(/\\(.)/g, '$1') }))
      // format!("Ports free: {list}") is "Ports free: {0}" for the translations.
      .map(({ called, text }) => { let index = 0; return { called, text: called ? text : text.replace(/\{\w*\}/g, () => `{${index++}}`) }; })
      .filter(({ called, text }) => called || known.has(text)).map(({ text }) => text);
  });
}

// Backend and main-process texts that reach uiText() through a variable
// (src/enhanced/backend_text.ts).
function backendKeys() {
  const backend = require(path.join(root, 'dist', 'ui', 'enhanced', 'backend_text.js'));
  return [...backend.KEYS, ...backend.templates()];
}

const REPLACED = new Set([
  'Skip repeated pairing the next time you open GarlicTransfer. Enabling this option may cause "download backend exited with status 1" on the next launch.',
  'Auto-save · Applies after restart',
  'Saved · Applies after restart',
  'On the PS5, open',
  'Settings → System → System Software → Data Transfer',
  'when it appears.',
  'and select',
  '{0} byte{1}',
  '{0} game{1}',
]);

function allKeys() {
  // The app's own scripts and the GarlicTransfer Enhanced additions.
  // Sorted: readdirSync order differs between file systems (NTFS, ext4, APFS).
  const files = [page, path.join(page, 'enhanced')].flatMap(folder => fs.readdirSync(folder)
    .filter(name => name.endsWith('.ts') && !name.endsWith('.d.ts'))
    .sort()
    .map(name => path.join(folder, name)));
  const known = new Set(JSON.parse(fs.readFileSync(path.join(page, 'locales', 'source.json'), 'utf8')));
  const catalog = upstreamCatalogKeys().filter(key => !REPLACED.has(key));
  const keys = [...htmlKeys(), ...files.flatMap(codeKeys), ...catalog, ...rustKeys(known), ...backendKeys()];
  return [...new Set(keys.filter(key => /[A-Za-z]/.test(key)))];
}

module.exports = { allKeys, htmlKeys, codeKeys };

if (require.main === module) {
  const keys = allKeys();
  if (process.argv.includes('--write')) {
    fs.writeFileSync(path.join(page, 'locales', 'source.json'), `${JSON.stringify(keys, null, 1)}\n`);
    console.log(`src/locales/source.json: ${keys.length} texts`);
  } else {
    process.stdout.write(`${JSON.stringify(keys, null, 1)}\n`);
  }
}
