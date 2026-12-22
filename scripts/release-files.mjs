// Copies what `tauri build` made to dist/release, under the names of our
// releases, and writes latest.yml / latest-linux.yml: the versions before
// 0.6.0 read the checksum of their update there.
//   node scripts/release-files.mjs [src-tauri/target/<target>/release]
//   node scripts/release-files.mjs --lists <folder>    only the two lists, for the files of a folder
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const { version } = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
const built = resolve(root, process.argv[2] || 'src-tauri/target/release');
const release = join(root, 'dist', 'release');
const name = end => `GarlicTransferEnhanced-${version}-${end}`;

const found = (folder, end) => {
  const place = join(built, 'bundle', folder);
  return existsSync(place) ? readdirSync(place).filter(file => file.endsWith(end) && file.includes(`_${version}_`)).map(file => join(place, file)) : [];
};
// Each list, its main file first.
const LISTS = { 'latest.yml': ['win-x64.exe', 'win-x64-portable.exe'], 'latest-linux.yml': ['linux-x86_64.AppImage', 'linux-amd64.deb'] };

function writeLists(folder) {
  for (const [list, ends] of Object.entries(LISTS)) {
    const entries = ends.map(name).filter(file => existsSync(join(folder, file))).map(url => {
      const data = readFileSync(join(folder, url));
      return { url, sha512: createHash('sha512').update(data).digest('base64'), size: data.length };
    });
    if (!entries.length) continue;
    const lines = [`version: ${version}`, 'files:'];
    for (const entry of entries) lines.push(`  - url: ${entry.url}`, `    sha512: ${entry.sha512}`, `    size: ${entry.size}`);
    lines.push(`path: ${entries[0].url}`, `sha512: ${entries[0].sha512}`, `releaseDate: '${new Date().toISOString()}'`, '');
    writeFileSync(join(folder, list), lines.join('\n'));
  }
}

function copyFiles() {
  const files = [
    [found('nsis', '-setup.exe'), 'win-x64.exe'],
    [[join(root, 'dist', 'portable.exe')].filter(existsSync), 'win-x64-portable.exe'],
    [found('appimage', '.AppImage'), 'linux-x86_64.AppImage'],
    [found('deb', '.deb'), 'linux-amd64.deb'],
    [found('dmg', '.dmg'), 'mac-universal.dmg'],
  ].filter(([from]) => from.length);
  if (!files.length) throw new Error(`Nothing to release in ${built}.`);
  rmSync(release, { recursive: true, force: true });
  mkdirSync(release, { recursive: true });
  for (const [from, to] of files) {
    if (from.length > 1) throw new Error(`Several files for ${name(to)}: ${from.join(', ')}`);
    copyFileSync(from[0], join(release, name(to)));
  }
}

const lists = process.argv[2] === '--lists';
const folder = lists ? resolve(process.argv[3]) : release;
if (!lists) copyFiles();
writeLists(folder);
for (const file of readdirSync(folder)) console.log(`${file}  ${(statSync(join(folder, file)).size / 1048576).toFixed(1)} MB`);
