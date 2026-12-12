// Unfinished download files. Added by GarlicTransfer Enhanced 0.5.0.
//
// dt_download writes each file as <name>.part and renames it when complete.
// A download stopped or cut in the middle left that .part file in the save
// folder for good. Once the backend has exited, the .part files of the
// download's folder are removed (only those, nothing else).

const fs = require('node:fs');
const path = require('node:path');

const MAX_DEPTH = 8;

// Function = Remove Partial Files
// Returns the number of .part files removed under `root`.
function removePartialFiles(root, depth = 0) {
  if (typeof root !== 'string' || !root || depth > MAX_DEPTH) return 0;
  let removed = 0;
  let entries = [];
  try { entries = fs.readdirSync(root, { withFileTypes: true }); } catch { return 0; }
  for (const entry of entries) {
    const full = path.join(root, entry.name);
    if (entry.isDirectory()) removed += removePartialFiles(full, depth + 1);
    else if (entry.isFile() && entry.name.endsWith('.part')) {
      try { fs.rmSync(full, { force: true }); removed += 1; } catch { /* in use: left for the next try */ }
    }
  }
  return removed;
}

// Function = After Exit
// Runs `removePartialFiles(root)` once `child` has exited (or at once).
function cleanAfterExit(child, root, onRemoved = () => {}) {
  const run = () => {
    const count = removePartialFiles(root);
    if (count) onRemoved(count);
  };
  if (!child || child.exitCode !== null || child.signalCode) run();
  else child.once('exit', run);
}

module.exports = { removePartialFiles, cleanAfterExit };
