// Saved PS5 pairings: recovery when the console refuses one, and the
// "Remember PS5 pairing" switch. Added by GarlicTransfer Enhanced.
//
// Upstream reused a refused pairing on every launch, so each browse ended
// with "download backend exited with status 1" until the user found and
// deleted the file. A refused pairing is now set aside and pairing starts
// again.
const fs = require('node:fs');
const path = require('node:path');
const { copyPairings } = require('./upstream_import.cjs');

// Function = Set Aside Refused Pairing
// Renames the pairing file so it is no longer used, but keeps it for
// diagnostics. Returns the new path, or null when there was nothing to move.
function setAsideRefusedPairing(prefixFile, now = () => new Date()) {
  if (typeof prefixFile !== 'string' || path.basename(prefixFile) !== 'pairing-prefix.bin') return null;
  try {
    const stat = fs.lstatSync(prefixFile);
    if (!stat.isFile() || stat.isSymbolicLink()) return null;
  } catch {
    return null;
  }
  const stamp = now().toISOString().replace(/[:.]/g, '-');
  const target = path.join(path.dirname(prefixFile), `pairing-prefix.refused-${stamp}.bin`);
  fs.renameSync(prefixFile, target);
  return target;
}

// Function = Keep Session Pairings
// When "Remember PS5 pairing" is turned on, keep the pairings made during
// this session (stored in a temporary folder until now).
function keepSessionPairings(sessionRoot, userData) {
  if (!sessionRoot || !userData) return 0;
  return copyPairings(path.join(sessionRoot, 'pairings'), path.join(userData, 'pairings'));
}

// Function = Forget Saved Pairings
// Deletes every saved pairing. Returns how many consoles were forgotten.
function forgetSavedPairings(userData) {
  const folder = path.join(userData, 'pairings');
  let stat;
  try {
    stat = fs.lstatSync(folder);
  } catch {
    return 0;
  }
  if (!stat.isDirectory() || stat.isSymbolicLink()) return 0;
  const consoles = fs.readdirSync(folder).filter(name => /^[0-9A-F]{12}-[0-9A-F]{8}$/i.test(name)).length;
  fs.rmSync(folder, { recursive: true, force: true });
  return consoles;
}

module.exports = { setAsideRefusedPairing, keepSessionPairings, forgetSavedPairings };
