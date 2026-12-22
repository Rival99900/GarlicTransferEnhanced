// Copies what `tauri build` made to dist/release, under the names of our
// releases, and writes latest.yml / latest-linux.yml: the versions before
// 0.6.0 read the checksum of their update there.
//   node scripts/release-files.mjs [src-tauri/target/<target>/release]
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
const files = [
  [found('nsis', '-setup.exe'), name('win-x64.exe'), 'latest.yml'],
  [[join(root, 'dist', 'portable.exe')].filter(existsSync), name('win-x64-portable.exe'), 'latest.yml'],
  [found('appimage', '.AppImage'), name('linux-x86_64.AppImage'), 'latest-linux.yml'],
  [found('deb', '.deb'), name('linux-amd64.deb'), 'latest-linux.yml'],
  [found('dmg', '.dmg'), name('mac-universal.dmg'), ''],
].filter(([from]) => from.length);
if (!files.length) throw new Error(`Nothing to release in ${built}.`);

rmSync(release, { recursive: true, force: true });
mkdirSync(release, { recursive: true });
const lists = {};
for (const [from, to, list] of files) {
  if (from.length > 1) throw new Error(`Several files for ${to}: ${from.join(', ')}`);
  copyFileSync(from[0], join(release, to));
  if (list) (lists[list] ||= []).push({ url: to, sha512: createHash('sha512').update(readFileSync(from[0])).digest('base64'), size: statSync(from[0]).size });
}
for (const [list, entries] of Object.entries(lists)) {
  const lines = [`version: ${version}`, 'files:'];
  for (const entry of entries) lines.push(`  - url: ${entry.url}`, `    sha512: ${entry.sha512}`, `    size: ${entry.size}`);
  lines.push(`path: ${entries[0].url}`, `sha512: ${entries[0].sha512}`, `releaseDate: '${new Date().toISOString()}'`, '');
  writeFileSync(join(release, list), lines.join('\n'));
}
for (const file of readdirSync(release)) console.log(`${file}  ${(statSync(join(release, file)).size / 1048576).toFixed(1)} MB`);
