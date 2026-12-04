// One-time import of settings from an installed official GarlicTransfer.
//
// GarlicTransfer Enhanced has its own data folder (its package name differs),
// so on the first launch it copies the official app's settings, saved account
// names and PS5 pairings. The GarlicSaves credential is NOT copied: every
// installation authorizes itself, as GarlicSaves expects.
// The save library itself is copied on request from the Library page
// (library_migration.cjs); storage settings that pointed at it are moved to
// Documents/GarlicTransferEnhanced.
const fs = require('node:fs');
const path = require('node:path');

const MARKER = 'upstream-import.json';
// Per-installation credential fields, left out of the imported config.ini.
const CREDENTIAL_FIELDS = new Set(['workerKey', 'workerKeyRevision', 'installationId', 'authorizedUser']);
// Not imported either: GarlicTransfer Enhanced starts with Garlic Classic.
const SKIPPED_FIELDS = new Set([...CREDENTIAL_FIELDS, 'uiLayout']);
// Storage paths that point into the official library move to this build's.
const STORAGE_FIELDS = new Set(['output', 'assets', 'metadata']);
const MAX_FILE_BYTES = 1024 * 1024;

// Function = Regular File Check
function regularFile(file) {
  try {
    const stat = fs.lstatSync(file);
    return stat.isFile() && !stat.isSymbolicLink() && stat.size <= MAX_FILE_BYTES;
  } catch {
    return false;
  }
}

// Function = Config Without Credentials
// `moveStorage` is [officialLibrary, enhancedLibrary]: storage paths inside
// the official library are pointed at this build's library instead.
function configWithoutCredentials(text, moveStorage = null) {
  const kept = [];
  for (const line of String(text).split(/\r?\n/)) {
    const index = line.indexOf('=');
    const key = index > 0 ? line.slice(0, index).trim() : '';
    if (key && SKIPPED_FIELDS.has(key)) continue;
    if (key && moveStorage && STORAGE_FIELDS.has(key)) {
      const value = line.slice(index + 1).trim();
      const [from, to] = moveStorage.map(folder => path.resolve(folder));
      const resolved = value ? path.resolve(value) : '';
      const relative = resolved ? path.relative(from, resolved) : '..';
      if (relative === '' || (!relative.startsWith('..') && !path.isAbsolute(relative))) {
        kept.push(`${key}=${path.join(to, relative)}`);
        continue;
      }
    }
    kept.push(line);
  }
  return `${kept.join('\n').replace(/\n+$/, '')}\n`;
}

// Function = Copy Pairings
// Pairing folders are named HOSTID-FIRMWARE and hold one 32-byte prefix.
function copyPairings(source, destination) {
  let copied = 0;
  let names = [];
  try {
    const stat = fs.lstatSync(source);
    if (!stat.isDirectory() || stat.isSymbolicLink()) return 0;
    names = fs.readdirSync(source);
  } catch {
    return 0;
  }
  for (const name of names) {
    if (!/^[0-9A-F]{12}-[0-9A-F]{8}$/i.test(name)) continue;
    const file = path.join(source, name, 'pairing-prefix.bin');
    try {
      const folder = fs.lstatSync(path.join(source, name));
      if (!folder.isDirectory() || folder.isSymbolicLink()) continue;
      const stat = fs.lstatSync(file);
      if (!stat.isFile() || stat.isSymbolicLink() || stat.size !== 32) continue;
    } catch {
      continue;
    }
    const target = path.join(destination, name, 'pairing-prefix.bin');
    if (fs.existsSync(target)) continue;
    fs.mkdirSync(path.dirname(target), { recursive: true, mode: 0o700 });
    fs.copyFileSync(file, target, fs.constants.COPYFILE_EXCL);
    fs.chmodSync(target, 0o600);
    copied++;
  }
  return copied;
}

// Function = Import Upstream Data
// `upstreamUserData` is one folder or a list tried in order; the first one
// with a config.ini is used. Returns what was imported, or null when there
// was nothing to do.
function importUpstreamData({ userData, upstreamUserData, moveStorage = null, now = () => new Date() }) {
  if (!userData) return null;
  const marker = path.join(userData, MARKER);
  if (fs.existsSync(marker) || fs.existsSync(path.join(userData, 'config.ini'))) return null;
  upstreamUserData = [].concat(upstreamUserData || [])
    .filter(folder => folder && path.resolve(folder) !== path.resolve(userData))
    .find(folder => regularFile(path.join(folder, 'config.ini')));
  if (!upstreamUserData) return null;
  const sourceConfig = path.join(upstreamUserData, 'config.ini');

  fs.mkdirSync(userData, { recursive: true });
  const result = { config: false, accounts: false, pairings: 0 };
  fs.writeFileSync(path.join(userData, 'config.ini'),
    configWithoutCredentials(fs.readFileSync(sourceConfig, 'utf8'), moveStorage), { mode: 0o600, flag: 'wx' });
  result.config = true;

  const accounts = path.join(upstreamUserData, 'account-list.json');
  const accountsTarget = path.join(userData, 'account-list.json');
  if (regularFile(accounts) && !fs.existsSync(accountsTarget)) {
    try {
      JSON.parse(fs.readFileSync(accounts, 'utf8'));
      fs.copyFileSync(accounts, accountsTarget, fs.constants.COPYFILE_EXCL);
      result.accounts = true;
    } catch {
      // A damaged account list stays behind; the app starts with an empty one.
    }
  }

  result.pairings = copyPairings(path.join(upstreamUserData, 'pairings'), path.join(userData, 'pairings'));
  fs.writeFileSync(marker, `${JSON.stringify({ importedAt: now().toISOString(), from: upstreamUserData, ...result }, null, 2)}\n`);
  return result;
}

module.exports = { importUpstreamData, configWithoutCredentials, copyPairings, CREDENTIAL_FIELDS };
