// Temporary files of one app session. Added by GarlicTransfer Enhanced.
//
// Upstream wrote its working folders straight into the system temporary folder
// (garlic-upload-*, garlic-download-session-*, garlic-pairing-*, Python
// tempfile folders). A transfer that failed, a crash or a forced close left
// them there, each holding a full copy of the saves: users found hundreds of
// megabytes in %TEMP%.
//
// Every temporary file of a session now lives in one folder,
//   <system temp>/GarlicTransferEnhanced/session-<pid>-<start>/
// with an owner.json naming the process. The folder is removed when the app
// quits. At the next start, the folders of sessions whose process is gone are
// removed, as are upstream-style folders older than six hours (the official
// GarlicTransfer may be running at the same time, so recent ones stay).
// The update folder sits beside the sessions: the installer still runs from it
// after the app has quit.
const fs = require('node:fs');
const path = require('node:path');

const LEGACY = /^(?:garlic-upload-|garlic-download-session-|garlic-pairing-)/;
const LEGACY_AGE_MS = 6 * 60 * 60 * 1000;
const UPDATE_AGE_MS = 3 * 24 * 60 * 60 * 1000;
const SESSION_AGE_MS = 3 * 24 * 60 * 60 * 1000;

// Function = Process Alive
function processAlive(pid) {
  if (!Number.isInteger(pid) || pid <= 0) return false;
  try { process.kill(pid, 0); return true; }
  catch (error) { return error.code === 'EPERM'; }
}

// Function = Folder Size
function folderSize(target, fsModule = fs) {
  let total = 0;
  let stat;
  try { stat = fsModule.lstatSync(target); } catch { return 0; }
  if (stat.isSymbolicLink()) return 0;
  if (!stat.isDirectory()) return stat.size;
  let names = [];
  try { names = fsModule.readdirSync(target); } catch { return 0; }
  for (const name of names) total += folderSize(path.join(target, name), fsModule);
  return total;
}

// Function = Remove Folder
function remove(target, fsModule = fs) {
  const size = folderSize(target, fsModule);
  try {
    // Never follow a link out of the temporary folder.
    if (fsModule.lstatSync(target).isSymbolicLink()) fsModule.unlinkSync(target);
    else fsModule.rmSync(target, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 });
    return size;
  } catch {
    return 0;
  }
}

// Function = Temp Session
function createTempSession({ base, productName, pid = process.pid, now = Date.now, alive = processAlive, fsModule = fs } = {}) {
  if (!base || !productName) throw new Error('A temporary folder and a product name are required.');
  const appBase = path.join(base, productName);
  const started = now();
  const root = path.join(appBase, `session-${pid}-${started.toString(36)}`);
  const update = path.join(appBase, 'update');
  let created = false;

  function ensure() {
    if (created) return root;
    fsModule.mkdirSync(root, { recursive: true, mode: 0o700 });
    // The save editor may have created the folder already (its store only
    // knows the path): the owner file is written either way.
    fsModule.writeFileSync(path.join(root, 'owner.json'), JSON.stringify({ pid, started }));
    created = true;
    return root;
  }

  // A sub-folder of this session (uploads, downloads, pairing…).
  function dir(name) {
    const target = path.join(ensure(), name);
    fsModule.mkdirSync(target, { recursive: true, mode: 0o700 });
    return target;
  }

  function owner(folder) {
    try { return JSON.parse(fsModule.readFileSync(path.join(folder, 'owner.json'), 'utf8')); }
    catch { return null; }
  }

  // Which leftovers can go: [{ path, kind }].
  function stale() {
    const found = [];
    let names = [];
    try { names = fsModule.readdirSync(appBase); } catch { names = []; }
    for (const name of names) {
      const folder = path.join(appBase, name);
      if (folder === root) continue;
      // The app never creates links here: one is removed (not followed).
      try { if (fsModule.lstatSync(folder).isSymbolicLink()) { found.push({ path: folder, kind: 'link' }); continue; } } catch { continue; }
      if (name.startsWith('session-')) {
        const info = owner(folder);
        if (info) {
          const old = Number.isFinite(info.started) && now() - info.started > SESSION_AGE_MS;
          if (!alive(info.pid) || old) found.push({ path: folder, kind: 'session' });
        } else {
          // No owner file yet: another run may be creating it right now.
          try { if (now() - fsModule.statSync(folder).mtimeMs > LEGACY_AGE_MS) found.push({ path: folder, kind: 'session' }); } catch {}
        }
      } else if (name === 'update') {
        try { if (now() - fsModule.statSync(folder).mtimeMs > UPDATE_AGE_MS) found.push({ path: folder, kind: 'update' }); } catch {}
      }
    }
    let legacy = [];
    try { legacy = fsModule.readdirSync(base); } catch { legacy = []; }
    for (const name of legacy) {
      if (!LEGACY.test(name)) continue;
      const folder = path.join(base, name);
      try {
        const stat = fsModule.lstatSync(folder);
        if (stat.isDirectory() && now() - stat.mtimeMs > LEGACY_AGE_MS) found.push({ path: folder, kind: 'legacy' });
      } catch {}
    }
    return found;
  }

  // Removes what earlier sessions left; returns { removed, bytes }.
  function sweep() {
    let removed = 0, bytes = 0;
    for (const item of stale()) {
      const size = remove(item.path, fsModule);
      if (!fsModule.existsSync(item.path)) { removed++; bytes += size; }
    }
    return { removed, bytes };
  }

  // Space taken by temporary files: this session, leftovers, the update.
  function usage() {
    const leftovers = stale();
    return {
      session: created ? folderSize(root, fsModule) : 0,
      leftovers: leftovers.reduce((sum, item) => sum + folderSize(item.path, fsModule), 0),
      folders: leftovers.length,
      folder: appBase,
    };
  }

  // Removes this session's folder (app quitting), also when only the save
  // editor created it.
  function close() {
    created = false;
    return fsModule.existsSync(root) ? remove(root, fsModule) : 0;
  }

  return { root, update, appBase, ensure, dir, sweep, stale, usage, close };
}

module.exports = { createTempSession, processAlive, folderSize };
