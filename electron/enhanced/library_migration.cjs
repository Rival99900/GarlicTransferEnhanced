// Offer to bring the official app's save library into GarlicTransfer
// Enhanced. Added by GarlicTransfer Enhanced.
//
// Enhanced keeps its saves in Documents/GarlicTransferEnhanced. When
// Documents/GarlicTransfer (the official app's library) has saves, the
// Library page offers to copy them, to use that folder instead, or to hide
// the offer. Files are copied, never moved: the official app keeps working.
const fs = require('node:fs');
const path = require('node:path');

const MARKER = 'library-migration.json';

// Function = Folder Statistics
// Counts regular files and bytes, without following symbolic links.
function folderStats(root, limit = 200000) {
  let files = 0;
  let bytes = 0;
  const pending = [root];
  while (pending.length && files < limit) {
    const folder = pending.pop();
    let entries = [];
    try {
      entries = fs.readdirSync(folder, { withFileTypes: true });
    } catch {
      continue;
    }
    for (const entry of entries) {
      const full = path.join(folder, entry.name);
      if (entry.isDirectory()) pending.push(full);
      else if (entry.isFile()) {
        files++;
        try { bytes += fs.statSync(full).size; } catch {}
      }
    }
  }
  return { files, bytes };
}

function realDirectory(folder) {
  try {
    const stat = fs.lstatSync(folder);
    return stat.isDirectory() && !stat.isSymbolicLink();
  } catch {
    return false;
  }
}

function readMarker(userData) {
  try {
    return JSON.parse(fs.readFileSync(path.join(userData, MARKER), 'utf8'));
  } catch {
    return null;
  }
}

function writeMarker(userData, value) {
  fs.mkdirSync(userData, { recursive: true });
  fs.writeFileSync(path.join(userData, MARKER), `${JSON.stringify(value, null, 2)}\n`);
}

// Function = Migration Status
// What the Library page shows. `available` is false once the user decided,
// when the folders are the same, or when the official library is empty.
function migrationStatus({ legacyRoot, currentRoot, userData }) {
  const decided = readMarker(userData);
  const base = { available: false, legacyRoot: legacyRoot || '', currentRoot: currentRoot || '', decision: decided?.decision || '' };
  if (!legacyRoot || !currentRoot || decided) return base;
  if (path.resolve(legacyRoot) === path.resolve(currentRoot) || !realDirectory(legacyRoot)) return base;
  const stats = folderStats(legacyRoot);
  if (!stats.files) return base;
  return { ...base, available: true, ...stats };
}

// Function = Copy Library
// Copies every file that does not exist yet in the Enhanced library.
// Existing files are never replaced. Symbolic links are skipped.
async function copyLibrary({ legacyRoot, currentRoot, userData, onProgress = () => {}, now = () => new Date() }) {
  if (!realDirectory(legacyRoot)) throw new Error('The GarlicTransfer library folder was not found.');
  const from = path.resolve(legacyRoot);
  const to = path.resolve(currentRoot);
  const inside = path.relative(from, to);
  if (inside === '' || (!inside.startsWith('..') && !path.isAbsolute(inside))) {
    throw new Error('Choose a save storage folder outside the GarlicTransfer library.');
  }
  let copied = 0;
  let skipped = 0;
  const pending = [''];
  while (pending.length) {
    const relative = pending.pop();
    const entries = await fs.promises.readdir(path.join(from, relative), { withFileTypes: true });
    for (const entry of entries) {
      const child = path.join(relative, entry.name);
      if (entry.isDirectory()) {
        await fs.promises.mkdir(path.join(to, child), { recursive: true });
        pending.push(child);
      } else if (entry.isFile()) {
        const target = path.join(to, child);
        if (fs.existsSync(target)) {
          skipped++;
          continue;
        }
        await fs.promises.mkdir(path.dirname(target), { recursive: true });
        await fs.promises.copyFile(path.join(from, child), target, fs.constants.COPYFILE_EXCL);
        const { mtime, atime } = await fs.promises.stat(path.join(from, child));
        await fs.promises.utimes(target, atime, mtime);
        copied++;
        if (copied % 25 === 0) onProgress({ copied, skipped });
      }
    }
  }
  writeMarker(userData, { decision: 'copied', at: now().toISOString(), from, to, copied, skipped });
  return { copied, skipped };
}

// Function = Remember Decision
function rememberDecision(userData, decision, now = () => new Date()) {
  if (!['dismissed', 'use-legacy'].includes(decision)) throw new Error('Unknown library decision.');
  writeMarker(userData, { decision, at: now().toISOString() });
}

module.exports = { migrationStatus, copyLibrary, rememberDecision, folderStats };
