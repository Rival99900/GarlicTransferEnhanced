// Builds the interface: src/*.ts → dist/ui/*.js, with the page, its styles and
// its icon. `--dev` keeps the code readable (tests, npm start).
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runInNewContext } from 'node:vm';
import { build, transform } from 'esbuild';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const source = join(root, 'src');
const target = join(root, 'dist', 'ui');
const dev = process.argv.includes('--dev');
const minify = !dev;

rmSync(target, { recursive: true, force: true });
const files = readdirSync(source, { recursive: true, withFileTypes: true }).filter(entry => entry.isFile()).map(entry => relative(source, join(entry.parentPath, entry.name)));
await Promise.all(files.map(async file => {
  const output = join(target, file.replace(/\.ts$/, '.js'));
  mkdirSync(dirname(output), { recursive: true });
  if (file.endsWith('.d.ts') || file.endsWith('source.json') || file.endsWith('.md')) return;
  if (file === 'bridge.ts') {
    await build({ entryPoints: [join(source, file)], outfile: output, bundle: true, format: 'iife', target: 'es2022', minify, logLevel: 'warning' });
  } else if (/\.(ts|css)$/.test(file)) {
    // Scripts share their names with each other: they are never renamed.
    const { code } = await transform(readFileSync(join(source, file), 'utf8'), {
      loader: file.endsWith('.ts') ? 'ts' : 'css', target: 'es2022', charset: 'utf8', sourcefile: file, minifyWhitespace: minify, minifySyntax: false,
      tsconfigRaw: { compilerOptions: { alwaysStrict: false } },
    });
    writeFileSync(output, code);
  } else {
    cpSync(join(source, file), output);
  }
}));
if (!dev) packLocales();

// The 25 languages have the same English texts: the packages keep them once
// (locales/texts.js), and each language only holds its own words, in the same
// order. 0.6 MB less for each package; the app reads them as before.
function packLocales() {
  const folder = join(target, 'locales');
  const order = JSON.parse(readFileSync(join(source, 'locales/source.json'), 'utf8'));
  const known = new Set(order);
  const helper = `window.GarlicTexts=(texts=>(words,rest)=>{const table={};words.forEach((word,at)=>{if(word!==0)table[texts[at]]=word});return Object.assign(table,rest)})(${JSON.stringify(order)});`;
  const read = code => {
    const calls = [];
    const keep = kind => (...args) => { calls.push([kind, ...args.slice(0, -1), typeof args.at(-1) === 'function' ? args.at(-1)() : args.at(-1)]); };
    const window = { GarlicI18n: { register: keep('register'), extend: keep('extend') } };
    runInNewContext(`${helper}var GarlicI18n=window.GarlicI18n,GarlicTexts=window.GarlicTexts;${code}`, { window });
    return calls;
  };
  for (const file of readdirSync(folder)) {
    const calls = read(readFileSync(join(folder, file), 'utf8'));
    const parts = calls.map(([kind, ...args]) => {
      const words = args.at(-1);
      const rest = Object.fromEntries(Object.entries(words).filter(([text]) => !known.has(text)));
      const mine = order.map(text => words[text] ?? 0);
      while (mine.at(-1) === 0) mine.pop();
      const table = `GarlicTexts(${JSON.stringify(mine)}${Object.keys(rest).length ? `,${JSON.stringify(rest)}` : ''})`;
      // Only "register" takes a function: the language in use alone is read.
      return `GarlicI18n.${kind}(${args.slice(0, -1).map(arg => JSON.stringify(arg)).join(',')},${kind === 'register' ? `()=>${table}` : table});`;
    });
    if (!parts.length) throw new Error(`${file} registers no language.`);
    const code = parts.join('\n');
    // What the app will read is what the file said, whatever the order.
    const sorted = calls => JSON.stringify(calls.map(call => [...call.slice(0, -1), Object.entries(call.at(-1)).sort(([a], [b]) => (a < b ? -1 : 1))]));
    if (sorted(read(code)) !== sorted(calls)) throw new Error(`${file} did not keep all its texts.`);
    writeFileSync(join(folder, file), code);
  }
  writeFileSync(join(folder, 'texts.js'), helper);
  const page = join(target, 'index.html');
  const first = '<script src="locales/';
  writeFileSync(page, readFileSync(page, 'utf8').replace(first, () => `<script src="locales/texts.js"></script>\n  ${first}`));
}

// Shown when a skin has no mascot of its own.
mkdirSync(join(target, 'skins/cmp'), { recursive: true });
cpSync(join(root, 'data/skins/cmp/mascot.webp'), join(target, 'skins/cmp/mascot.webp'));
console.log(`Interface built in dist/ui (${files.length} files${minify ? '' : ', readable'}).`);
