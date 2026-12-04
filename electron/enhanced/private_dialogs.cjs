// System file windows in Privacy mode. Added by GarlicTransfer Enhanced.
//
// Windows, macOS and Linux draw the open and save windows themselves, so the
// app cannot blur them. In Privacy mode they open in the saves folder
// (Documents/GarlicTransferEnhanced) instead of the last folder used, which
// often shows a user name or private folders. The window itself is unchanged.
const fs = require('node:fs');
const path = require('node:path');

// Function = Private Dialog Options
function privateOptions(options = {}, folder, kind) {
  if (!folder) return options;
  if (kind === 'save') return { ...options, defaultPath: path.join(folder, path.basename(options.defaultPath || '')) };
  return { ...options, defaultPath: folder };
}

// Function = Install
// Wraps dialog.showOpenDialog and dialog.showSaveDialog.
function installPrivateDialogs(dialog, { enabled, folder }) {
  if (!dialog || dialog.__garlicPrivate) return dialog;
  const wrap = (kind, original) => (...args) => {
    if (!enabled()) return original(...args);
    const index = args.length && args[args.length - 1] && typeof args[args.length - 1] === 'object'
      && !args[args.length - 1].webContents ? args.length - 1 : -1;
    const target = folder();
    let usable = '';
    try { usable = target && fs.statSync(target).isDirectory() ? target : ''; } catch {}
    const options = privateOptions(index >= 0 ? args[index] : {}, usable, kind);
    const next = index >= 0 ? args.map((value, position) => (position === index ? options : value)) : [...args, options];
    return original(...next);
  };
  if (typeof dialog.showOpenDialog === 'function') dialog.showOpenDialog = wrap('open', dialog.showOpenDialog.bind(dialog));
  if (typeof dialog.showSaveDialog === 'function') dialog.showSaveDialog = wrap('save', dialog.showSaveDialog.bind(dialog));
  dialog.__garlicPrivate = true;
  return dialog;
}

module.exports = { installPrivateDialogs, privateOptions };
