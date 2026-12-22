// Gathers the files the app reads next to its exe, in dist/resources:
// the Python backend, the titles, the skins, the release notes, and Python
// itself on Windows. `--zip` also packs them for the portable exe.
import { cpSync, existsSync, mkdirSync, readdirSync, rmSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const target = join(root, 'dist', 'resources');
const windows = process.argv.includes('--windows') || process.platform === 'win32' && !process.argv.includes('--no-python');

rmSync(target, { recursive: true, force: true });
function copy(from, to, keep = () => true) {
  cpSync(join(root, from), join(target, to), { recursive: true, filter: file => !/__pycache__|\.pyc$/.test(file) && (statSync(file).isDirectory() || keep(file.replaceAll('\\', '/'))) });
}
copy('poc', 'poc', file => /\/poc\/(?:dt_[^/]*\.py|templates\/single-save\.db|local_worker\/(?:garlic-local-worker\.elf|BUILD-METADATA\.json|LICENSE|UPSTREAM\.md|README\.md))$/.test(file));
copy('data', 'data', file => !file.endsWith('.tsv'));
copy('skins', 'skins');
copy('.github/release-notes', 'release-notes', file => /\/v[^/]*\.md$/.test(file));
copy('requirements.txt', 'requirements.txt');
copy('LICENSE', 'LICENSE');
if (process.platform === 'linux' && !windows) copy('build/linux', 'build/linux', file => file.endsWith('.policy'));
if (windows) {
  if (!existsSync(join(root, 'build/windows-python/python.exe'))) throw new Error('build/windows-python is missing: see build/windows/README.md.');
  copy('build/windows-python', 'python');
  copy('build/windows/Garlic-Firewall-Helper.bat', 'Garlic-Firewall-Helper.bat');
}
// Empty folders left by the filters.
(function prune(folder) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) if (entry.isDirectory()) prune(join(folder, entry.name));
  if (!readdirSync(folder).length) rmSync(folder, { recursive: true });
})(target);
mkdirSync(target, { recursive: true });
if (process.argv.includes('--zip')) {
  const archive = join(root, 'dist', 'resources.zip');
  rmSync(archive, { force: true });
  if (process.platform === 'win32') execFileSync('tar', ['-a', '-c', '-f', archive, '*'], { cwd: target, shell: true });
  else execFileSync('zip', ['-q', '-r', '-X', '-9', archive, '.'], { cwd: target });
}
console.log(`Files of the app ready in dist/resources${windows ? ', with Python for Windows' : ''}.`);
