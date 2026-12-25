// Gathers the files the app reads next to its exe, in dist/resources:
// the Python backend, the titles, the skins, the release notes, and Python
// itself on Windows and macOS. `--pack` also packs them for the portable exe.
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const target = join(root, 'dist', 'resources');
const python = !process.argv.includes('--no-python');
// Tauri says for which system it builds: it can be Windows from Linux.
const windows = process.argv.includes('--windows') || process.env.TAURI_ENV_PLATFORM === 'windows' || process.platform === 'win32' && python;

// The GTA VI engine without its comments (build/python/slim_engine.py). Only the
// packages need it: a build without Python keeps the files as they are.
function slimEngine() {
  if (!process.argv.includes('--no-python')) runPython('build/python/slim_engine.py', join(target, 'poc/gta6'));
}

function runPython(script, ...args) {
  for (const program of process.platform === 'win32' ? ['python', 'py'] : ['python3', 'python']) {
    try { return execFileSync(program, [join(root, script), ...args], { stdio: 'inherit' }); } catch (error) { if (error.code !== 'ENOENT') throw error; }
  }
  throw new Error('Python 3 is needed to build the packages.');
}

rmSync(target, { recursive: true, force: true });
function copy(from, to, keep = () => true) {
  cpSync(join(root, from), join(target, to), { recursive: true, dereference: true, filter: file => !/__pycache__|\.pyc$/.test(file) && (statSync(file).isDirectory() || keep(file.replaceAll('\\', '/'))) });
}
copy('poc', 'poc', file => /\/poc\/(?:dt_[^/]*\.py|gta6\/.*|templates\/single-save\.db|local_worker\/(?:BUILD-METADATA\.json|LICENSE|UPSTREAM\.md|README\.md))$/.test(file));
slimEngine();
copy('data/PlayStation-Titles-LICENSE.txt', 'data/PlayStation-Titles-LICENSE.txt'); // the lists are in the app
copy('data/skins', 'data/skins');
copy('.github/release-notes', 'release-notes', file => /\/v[^/]*\.md$/.test(file));
copy('requirements.txt', 'requirements.txt');
copy('LICENSE', 'LICENSE');
if (windows) {
  if (!existsSync(join(root, 'build/windows-python/python.exe'))) throw new Error('build/windows-python is missing: run python build/python/bundle_windows_python.py first.');
  copy('build/windows-python', 'python');
  copy('build/windows/Garlic-Firewall-Helper.bat', 'Garlic-Firewall-Helper.bat');
}
// Both architectures: the app is universal and starts the Python of its own.
if (process.platform === 'darwin' && !windows && python) {
  for (const arch of ['arm64', 'x64']) {
    const site = `build/macos-python/${arch}/lib/python3.12/site-packages`;
    for (const needed of [`build/macos-python/${arch}/bin/python3`, `${site}/cryptography`, `${site}/psutil`]) {
      if (!existsSync(join(root, needed))) throw new Error(`${needed} is missing: run python3 build/python/bundle_macos_python.py first.`);
    }
  }
  copy('build/macos-python', 'python');
}
// Empty folders left by the filters.
(function prune(folder) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) if (entry.isDirectory()) prune(join(folder, entry.name));
  if (!readdirSync(folder).length) rmSync(folder, { recursive: true });
})(target);
mkdirSync(target, { recursive: true });
if (process.argv.includes('--pack')) {
  // Size of the list, the list ([[path, size]...]), then every file: read by
  // src-tauri/src/portable.rs. Compressed as one block, files of a kind together.
  const files = readdirSync(target, { recursive: true, withFileTypes: true }).filter(entry => entry.isFile())
    .map(entry => join(entry.parentPath, entry.name).slice(target.length + 1).replaceAll('\\', '/'))
    .sort((a, b) => extname(a).localeCompare(extname(b)) || a.localeCompare(b));
  const parts = files.map(file => readFileSync(join(target, file)));
  const list = Buffer.from(JSON.stringify(files.map((file, index) => [file, parts[index].length])));
  const size = Buffer.alloc(4);
  size.writeUInt32LE(list.length);
  const plain = join(root, 'dist', 'resources.tmp');
  writeFileSync(plain, Buffer.concat([size, list, ...parts]));
  runPython('build/python/pack_resources.py', plain, join(root, 'dist', 'resources.pack'));
  rmSync(plain);
}
console.log(`Files of the app ready in dist/resources${windows ? ', with Python for Windows' : ''}.`);
