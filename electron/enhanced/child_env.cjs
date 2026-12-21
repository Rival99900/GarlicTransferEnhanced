// Environment for Python backends. Added by GarlicTransfer Enhanced.
// Points TMP, TEMP and TMPDIR at this run's temporary session folder
// (enhanced/temp_session.cjs) so Python tempfile folders are removed with it.
let temporaryRoot = '';

// A folder, or a function returning it: the session folder is then created
// only when a backend actually starts.
function setTemporaryRoot(folder) {
  temporaryRoot = typeof folder === 'function' ? folder : folder ? String(folder) : '';
}

// Function = Child Environment
function childEnv(extra = {}) {
  const folder = typeof temporaryRoot === 'function' ? temporaryRoot() : temporaryRoot;
  const temp = folder ? { TMP: folder, TEMP: folder, TMPDIR: folder } : {};
  // GarlicTransfer Enhanced 0.6.0: Python in UTF-8 mode, whatever the Windows
  // code page (a Chinese GBK code page broke the JSON options, #108).
  return { ...process.env, PYTHONUTF8: '1', ...temp, ...extra };
}

module.exports = { setTemporaryRoot, childEnv };
