// Copies kept by the daily automatic backup (N2). Added by GarlicTransfer
// Enhanced 0.5.0.
//
// Before the automatic "Back Up All Saves" replaces the Library copies of a
// PS5's users, their folders (<saves folder>/Saves/<user>) are copied to
// <saves folder>/Auto backups/<PS5 ID>/<date time>/Saves/<user>. Only the
// last 3 copies of each PS5 are kept. The folder has no transfer metadata,
// so the Library does not list it as a PS5.
const fs = require('node:fs');
const path = require('node:path');

const FOLDER = 'Auto backups';
const KEEP = 3;

function stamp(now) {
  const date = new Date(now);
  const pad = value => String(value).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}-${pad(date.getMinutes())}`;
}

// Function = Snapshot
// Returns { folder, users } (users copied), or null when nothing was there.
async function snapshot({ root, hostId, users = [], now = Date.now(), keep = KEEP, fileSystem = fs.promises }) {
  if (typeof root !== 'string' || !root || !/^[0-9a-fA-F]{12}$/.test(String(hostId || ''))) {
    throw new Error('Choose a saves folder and a discovered PS5 first.');
  }
  const ids = [...new Set(users.map(user => String(user).toLowerCase()))].filter(user => /^[0-9a-f]{8}$/.test(user));
  const base = path.join(root, FOLDER, String(hostId).toUpperCase());
  const target = path.join(base, stamp(now));
  const copied = [];
  for (const user of ids) {
    const source = path.join(root, 'Saves', user);
    try {
      if (!(await fileSystem.stat(source)).isDirectory()) continue;
    } catch {
      continue;
    }
    await fileSystem.mkdir(path.join(target, 'Saves'), { recursive: true });
    await fileSystem.cp(source, path.join(target, 'Saves', user), { recursive: true, errorOnExist: false, force: true });
    copied.push(user);
  }
  await prune(base, keep, fileSystem);
  return copied.length ? { folder: target, users: copied } : null;
}

// Function = Prune
// Keeps the `keep` newest copies (their names sort by date).
async function prune(base, keep = KEEP, fileSystem = fs.promises) {
  let names = [];
  try {
    names = (await fileSystem.readdir(base, { withFileTypes: true }))
      .filter(entry => entry.isDirectory() && /^\d{4}-\d{2}-\d{2} \d{2}-\d{2}$/.test(entry.name)).map(entry => entry.name).sort();
  } catch {
    return [];
  }
  const removed = names.slice(0, Math.max(0, names.length - keep));
  for (const name of removed) await fileSystem.rm(path.join(base, name), { recursive: true, force: true });
  return removed;
}

module.exports = { snapshot, prune, stamp, FOLDER, KEEP };
