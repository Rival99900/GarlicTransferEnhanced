'use strict';

// GarlicTransfer Enhanced: which file names in a save folder are encrypted
// saves. Same rules as poc/dt_console_manifest.py (ready_file_name and
// stray_note), so the Library, Upload and the Python backend agree.
//
// Games name their saves as they like: "sdimg_<name>" on PS5, "<name>" with a
// "<name>.bin" sealed key on PS4, and the name can end in any short suffix,
// ".txt" included (some games do; GarlicTransfer 0.4.19 accepted them).

const path = require('path');

const EXTENSIONS = new Set(['', '.bin', '.img', '.save', '.dat']);
const NOT_SAVE = new Set(['.json', '.db', '.sqlite', '.sqlite3', '.log', '.ini', '.xml', '.csv', '.md', '.html', '.htm',
  '.pdf', '.png', '.jpg', '.jpeg', '.gif', '.webp', '.bmp', '.ico', '.zip', '.7z', '.rar', '.gz', '.tar', '.exe', '.dll',
  '.lnk', '.url', '.ds_store', '.py', '.js', '.bat', '.ps1', '.sh']);

// Function = Save File Name
function saveFileName(name) {
  if (typeof name !== 'string' || !name || path.basename(name) !== name || /[\\/:\x00-\x1f]/.test(name)) return false;
  const lower = name.toLowerCase();
  if (lower.startsWith('.') || /(?:\.backup(?:[-.]|$)|\.bak(?:[-.]|$)|\.(?:part|tmp|temp)(?:[-.]|$))/.test(lower)) return false;
  if (/\.(?:json|db|sqlite3?|log|ini|xml|csv)$/.test(lower)) return false;
  const suffix = path.extname(lower);
  return lower.startsWith('sdimg_') || EXTENSIONS.has(suffix)
    || (!NOT_SAVE.has(suffix) && suffix.length <= 9 && /^\.[0-9a-z_-]+$/.test(suffix));
}

// Function = Stray Note
// A ".txt" file is a save only when it looks like one: a PS5 image
// ("sdimg_….txt") or a PS4 save with its "<name>.bin" sealed key next to it.
// Any other text file in the folder (notes, read-me) is left alone.
function strayNote(name, siblings) {
  const lower = String(name).toLowerCase();
  if (!lower.endsWith('.txt') || lower.startsWith('sdimg_')) return false;
  const names = new Set([...siblings].map(item => String(item).toLowerCase()));
  return !names.has(`${lower}.bin`);
}

// Function = Save Files In Folder
// The names among `names` (one folder) that are saves.
function saveFilesIn(names) {
  const list = [...names];
  return list.filter(name => saveFileName(name) && !strayNote(name, list));
}

module.exports = { saveFileName, strayNote, saveFilesIn };
