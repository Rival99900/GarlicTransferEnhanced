// Saves folder check before an upload. Added by GarlicTransfer Enhanced.
//
// An upload needs the console's user list, kept in the saves folder after a
// download. When the folder in Settings is wrong (an old path, a renamed
// folder), the app used to read the list from the PS5 again, which asks for a
// console restart, while the person only wanted to send a save. This module
// tells the interface whether the folder holds saves and points to other
// folders that do.
const fs = require('node:fs');
const path = require('node:path');
const folderPaths = require('../folder_paths.js');

const SAVE_LIMIT = 1000;

// Function = Count Saves
// Counts encrypted save folders (sdimg_…) and save files in <root>/Saves, at
// most four levels down: Saves/<account>/<title>/sdimg_….
function countSaves(root, { fsModule = fs, limit = SAVE_LIMIT } = {}) {
  let count = 0;
  const walk = (folder, depth) => {
    if (count >= limit || depth > 4) return;
    let entries;
    try {
      entries = fsModule.readdirSync(folder, { withFileTypes: true });
    } catch {
      return;
    }
    for (const entry of entries) {
      if (count >= limit) return;
      if (entry.isSymbolicLink?.()) continue;
      if (/^sdimg_/i.test(entry.name)) {
        count++;
        continue;
      }
      if (entry.isDirectory()) walk(path.join(folder, entry.name), depth + 1);
    }
  };
  walk(path.join(root, folderPaths.FOLDERS.saves), 1);
  return count;
}

// Function = Describe
function describe(root, hostId, fsModule) {
  const clean = String(root || '').trim();
  let exists = false;
  try {
    exists = Boolean(clean) && fsModule.statSync(clean).isDirectory();
  } catch {
    exists = false;
  }
  const manifest = exists && /^[0-9a-f]{12}$/i.test(String(hostId || ''))
    && fsModule.existsSync(folderPaths.consoleManifestPath(clean, String(hostId)));
  return { path: clean, exists, saves: exists ? countSaves(clean, { fsModule }) : 0, manifest: Boolean(manifest) };
}

// Function = Check Saves Folder
// root: the saves folder from Settings. hostId: the selected PS5.
// places: other folders worth suggesting (Documents/GarlicTransferEnhanced, …).
function checkSavesFolder({ root, hostId, places = [], fsModule = fs } = {}) {
  const current = describe(root, hostId, fsModule);
  const same = value => path.resolve(value).toLowerCase() === path.resolve(current.path || '.').toLowerCase();
  const candidates = [];
  for (const place of places) {
    if (!place || same(place) || candidates.some(item => item.path === place)) continue;
    const found = describe(place, hostId, fsModule);
    if (found.exists && (found.saves > 0 || found.manifest)) candidates.push(found);
  }
  // The folder that knows this PS5 comes first, then the one with most saves.
  candidates.sort((a, b) => Number(b.manifest) - Number(a.manifest) || b.saves - a.saves);
  return { ...current, ready: current.exists && (current.manifest || current.saves > 0), candidates };
}

module.exports = { checkSavesFolder, countSaves };
