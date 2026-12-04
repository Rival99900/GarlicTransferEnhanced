#!/usr/bin/env node
// Lists every English interface text that can be translated.
//
//   node scripts/i18n-keys.cjs            → prints the keys as JSON
//   node scripts/i18n-keys.cjs --write    → updates electron/locales/source.json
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
const { JSDOM } = require('jsdom');

const root = path.resolve(__dirname, '..');
const electron = path.join(root, 'electron');
const TRANSLATORS = new Set(['uiText', 't', 'translate']);

// Function = HTML Keys
function htmlKeys() {
  const html = fs.readFileSync(path.join(electron, 'index.html'), 'utf8').replace(/<script[^>]*><\/script>/g, '');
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
  const source = fs.readFileSync(file, 'utf8');
  let ast;
  try {
    ast = espree.parse(source, { ecmaVersion: 2023, sourceType: file.endsWith('.mjs') ? 'module' : 'script' });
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
  new Function('module', 'require', 'globalThis', fs.readFileSync(path.join(electron, 'locales', 'zh-CN.js'), 'utf8'))(
    { exports: {} }, () => i18n, { GarlicI18n: i18n });
  return Object.keys(messages);
}

// Catalog texts that GarlicTransfer Enhanced replaced; they are no longer shown.
// Support card labels live in project.cjs and reach uiText() through a variable.
function supportKeys() {
  const { SUPPORT_LINKS } = require(path.join(electron, 'enhanced', 'project.cjs'));
  return SUPPORT_LINKS.flatMap(link => (link.id === 'repository' ? [link.label] : [link.label, link.detail]));
}

// Backend and main-process texts that reach uiText() through a variable
// (electron/enhanced/backend_text.js).
function backendKeys() {
  const backend = require(path.join(electron, 'enhanced', 'backend_text.js'));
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
  const files = [electron, path.join(electron, 'enhanced')].flatMap(folder => fs.readdirSync(folder)
    .filter(name => /\.(c?js)$/.test(name))
    .sort()
    .map(name => path.join(folder, name)));
  const catalog = upstreamCatalogKeys().filter(key => !REPLACED.has(key));
  const keys = [...htmlKeys(), ...files.flatMap(codeKeys), ...catalog, ...supportKeys(), ...backendKeys()];
  return [...new Set(keys.filter(key => /[A-Za-z]/.test(key)))];
}

module.exports = { allKeys, htmlKeys, codeKeys };

if (require.main === module) {
  const keys = allKeys();
  if (process.argv.includes('--write')) {
    fs.writeFileSync(path.join(electron, 'locales', 'source.json'), `${JSON.stringify(keys, null, 1)}\n`);
    console.log(`electron/locales/source.json: ${keys.length} texts`);
  } else {
    process.stdout.write(`${JSON.stringify(keys, null, 1)}\n`);
  }
}
