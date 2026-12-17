#!/usr/bin/env node
// Brings ios/ up to date with jxz4y/GarlicTransfer-iOS, the standalone iOS
// port. Usage:
//   git clone https://github.com/jxz4y/GarlicTransfer-iOS /tmp/garlic-ios
//   node scripts/sync-ios.cjs /tmp/garlic-ios
// Every file of the checkout except .git and .github replaces ios/ (files
// that are gone upstream are removed), and ios/UPSTREAM.json records the
// commit, version and latest release tag. Files in build/ios-overrides/ then replace their
// counterpart (the Enhanced app icon, for example) and are listed in
// ios/UPSTREAM.json. Then the patches in build/ios-patches/ (changes of
// GarlicTransfer Enhanced, such as the pairing window of 0.5.5) are applied
// with git apply; one that no longer applies is reported and left out.
// The build itself is .github/workflows/ios.yml, adapted from the port's own
// workflow.
const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

const source = path.resolve(process.argv[2] || '');
const target = path.resolve(__dirname, '../ios');
const overrides = path.resolve(__dirname, '../build/ios-overrides');
const SKIP = new Set(['.git', '.github', 'UPSTREAM.json']);
if (!process.argv[2] || !fs.existsSync(path.join(source, 'project.yml'))) {
  console.error('Usage: node scripts/sync-ios.cjs <GarlicTransfer-iOS checkout>');
  process.exit(2);
}

// Function = List Files
function files(root, base = root) {
  const out = [];
  for (const entry of fs.readdirSync(root, { withFileTypes: true })) {
    if (root === base && SKIP.has(entry.name)) continue;
    const full = path.join(root, entry.name);
    if (entry.isSymbolicLink()) throw new Error(`Link in the iOS checkout: ${path.relative(base, full)}`);
    if (entry.isDirectory()) out.push(...files(full, base));
    else out.push(path.relative(base, full));
  }
  return out;
}

const wanted = new Set(files(source));
const overridden = fs.existsSync(overrides) ? files(overrides) : [];
for (const file of overridden) wanted.add(file);
const origin = file => (overridden.includes(file) ? path.join(overrides, file) : path.join(source, file));
let copied = 0, removed = 0;
for (const file of fs.existsSync(target) ? files(target) : []) {
  if (!wanted.has(file)) { fs.rmSync(path.join(target, file)); removed++; }
}
for (const file of wanted) {
  const from = origin(file), to = path.join(target, file);
  const data = fs.readFileSync(from);
  if (fs.existsSync(to) && fs.readFileSync(to).equals(data)) continue;
  fs.mkdirSync(path.dirname(to), { recursive: true });
  fs.writeFileSync(to, data);
  copied++;
}
// Empty folders left behind.
(function prune(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) if (entry.isDirectory()) prune(path.join(dir, entry.name));
  if (dir !== target && !fs.readdirSync(dir).length) fs.rmdirSync(dir);
})(target);

// Function = Apply Patches
const patchFolder = path.resolve(__dirname, '../build/ios-patches');
const repository = path.resolve(__dirname, '..');
const patches = { applied: [], failed: [] };
for (const name of fs.existsSync(patchFolder) ? fs.readdirSync(patchFolder).filter(file => file.endsWith('.patch')).sort() : []) {
  try {
    execFileSync('git', ['apply', '--whitespace=nowarn', path.join(patchFolder, name)], { cwd: repository, stdio: 'pipe' });
    patches.applied.push(name);
  } catch (error) {
    patches.failed.push(name);
    console.warn(`Patch ${name} no longer applies: ${String(error.stderr || error.message).trim()}`);
  }
}

const git = args => execFileSync('git', ['-C', source, ...args], { encoding: 'utf8' }).trim();
const project = fs.readFileSync(path.join(source, 'project.yml'), 'utf8');
const record = {
  repository: 'https://github.com/jxz4y/GarlicTransfer-iOS',
  commit: git(['rev-parse', 'HEAD']),
  date: git(['log', '-1', '--format=%cI']),
  version: (project.match(/MARKETING_VERSION:\s*([\d.]+)/) || [])[1] || '',
  // The port publishes its releases under a tag (v0.4.24) while project.yml
  // can still name the previous version; ios.yml builds with the release's.
  release: (() => {
    try { return git(['describe', '--tags', '--abbrev=0', '--match', 'v[0-9]*']).replace(/^v/, ''); } catch { return ''; }
  })(),
  build: (project.match(/CURRENT_PROJECT_VERSION:\s*(\d+)/) || [])[1] || '',
  overrides: overridden.map(file => file.split(path.sep).join('/')).sort(),
  patches: patches.applied,
};
fs.writeFileSync(path.join(target, 'UPSTREAM.json'), JSON.stringify(record, null, 2) + '\n');
console.log(`ios/ synced with ${record.commit.slice(0, 7)} (${record.release || record.version}): ${copied} files updated, ${removed} removed`
  + `, ${patches.applied.length} patch(es) applied`);
if (patches.failed.length) process.exitCode = 1;
