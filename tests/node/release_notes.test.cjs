// GarlicTransfer Enhanced: release notes rendered in the update window.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const notes = require('../../electron/enhanced/release_notes.js');

const root = path.resolve(__dirname, '../..');
const SAMPLE = `**GarlicTransfer Enhanced 0.4.40**, based on GarlicTransfer.

### In short
- **Faster portable exe**: unpacked *once* per version.
- Temporary files removed at quit, see [the release](https://github.com/Rival99900/GarlicTransferEnhanced/releases).
  - nested detail with \`code\`
1. First
2. Second

### Additions
- Something long.

## Credits
Thanks to everyone.`;

// Function = Container
function container() {
  const dom = new JSDOM('<div id="notes"></div>');
  return { dom, element: dom.window.document.getElementById('notes') };
}

test('the summary is the "In short" section, or the notes without credits', () => {
  assert.match(notes.summary(SAMPLE), /^- \*\*Faster portable exe\*\*/);
  assert.doesNotMatch(notes.summary(SAMPLE), /Additions|Credits/);
  const plain = 'Intro line.\n\n### Fixes\n- one\n\n---\n\nCredits text';
  assert.equal(notes.summary(plain), 'Intro line.\n\n### Fixes\n- one');
  assert.doesNotMatch(notes.main(SAMPLE), /Thanks to everyone/);
});

test('Markdown renders as elements: bold, italic, code, links, lists and headings', () => {
  const { element } = container();
  const opened = [];
  notes.render(element, SAMPLE, { openLink: url => opened.push(url) });
  assert.equal(element.querySelector('strong').textContent, 'GarlicTransfer Enhanced 0.4.40');
  assert.equal(element.querySelector('h5').textContent, 'In short');
  const items = element.querySelector(':scope > ul').querySelectorAll(':scope > li');
  assert.equal(items.length, 2);
  assert.equal(items[0].querySelector('strong').textContent, 'Faster portable exe');
  assert.equal(items[0].querySelector('em').textContent, 'once');
  assert.equal(items[1].querySelector(':scope > ul > li code').textContent, 'code');
  assert.equal(element.querySelectorAll('ol > li').length, 2);
  const link = element.querySelector('a');
  link.click();
  assert.deepEqual(opened, ['https://github.com/Rival99900/GarlicTransferEnhanced/releases']);
  assert.doesNotMatch(element.textContent, /\*\*|###|\]\(/);
});

test('HTML and unsafe links in notes stay text', () => {
  const { element } = container();
  notes.render(element, '<img src=x onerror=alert(1)> [click](javascript:alert(1)) <script>x</script>');
  assert.equal(element.querySelector('img, script, a'), null);
  assert.match(element.textContent, /<img src=x onerror=alert\(1\)> click <script>x<\/script>/);
});

test('the update window shows the summary first, then everything on demand', () => {
  const { dom, element } = container();
  notes.show(element, SAMPLE, { text: value => value });
  assert.doesNotMatch(element.textContent, /Something long/);
  const more = element.querySelector('.release-notes-more');
  assert.equal(more.textContent, 'Show all release notes');
  more.click();
  assert.match(element.textContent, /Something long/);
  assert.doesNotMatch(element.textContent, /Thanks to everyone/);
  notes.show(element, '', { text: value => `T:${value}` });
  assert.equal(element.textContent, 'T:No release notes were provided for this version.');
  dom.window.close();
});

test('the release notes of the current version have a short "In short" section', () => {
  const { version } = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8'));
  const file = path.join(root, '.github/release-notes', `v${version}.md`);
  assert.ok(fs.existsSync(file), `missing ${path.relative(root, file)}`);
  const summary = notes.summary(fs.readFileSync(file, 'utf8'));
  assert.ok(/^### In short$/m.test(fs.readFileSync(file, 'utf8')), 'no "### In short" heading');
  assert.ok(summary.length > 0 && summary.length <= 700, `In short is ${summary.length} characters`);
});
