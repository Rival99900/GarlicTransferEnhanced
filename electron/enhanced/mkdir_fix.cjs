// Windows folder creation fix. Added by GarlicTransfer Enhanced 0.5.0.
//
// Since Electron 45 (Node 22), fs.mkdir(path, { recursive: true }) can fail
// on Windows with "ENOENT: no such file or directory, mkdir '\\?'" for a
// folder that exists or whose parent exists (seen on a D:\ saves folder):
// Node walks up a "\\?\" path and gives up at the prefix. This wraps the
// three recursive forms (callback, sync, promise): when the native call
// fails, the folder is created one level at a time without the recursive
// flag, as mkdirp does. Other errors and non-recursive calls are unchanged.
const fs = require('node:fs');
const path = require('node:path');

// Function = Missing Levels
// The folders to create, from the first missing one down to `target`.
function missingLevels(target, exists) {
  const levels = [];
  let current = path.resolve(target);
  while (!exists(current)) {
    levels.unshift(current);
    const parent = path.dirname(current);
    if (parent === current) break;
    current = parent;
  }
  return levels;
}

function isDirectory(fileSystem, folder) {
  try {
    return fileSystem.statSync(folder).isDirectory();
  } catch {
    return false;
  }
}

// Function = Make Levels
// Returns the first folder created (like the native recursive call), or
// undefined when it already existed.
function makeLevelsSync(fileSystem, target, mode, original) {
  const levels = missingLevels(target, folder => isDirectory(fileSystem, folder));
  for (const level of levels) {
    try {
      original.call(fileSystem, level, mode === undefined ? undefined : { mode });
    } catch (error) {
      if (error.code !== 'EEXIST' || !isDirectory(fileSystem, level)) throw error;
    }
  }
  return levels[0];
}

function recursiveOptions(options) {
  return options && typeof options === 'object' && options.recursive === true;
}

// Function = Install
// Patches `fileSystem` (node:fs by default) once, on Windows only unless
// `force` is set (tests).
function install({ fileSystem = fs, platform = process.platform, force = false } = {}) {
  if ((platform !== 'win32' && !force) || fileSystem.mkdirSync.gteMkdirFix) return false;
  const originalSync = fileSystem.mkdirSync;
  const originalAsync = fileSystem.mkdir;
  const originalPromise = fileSystem.promises.mkdir;

  const patchedSync = function mkdirSync(target, options) {
    try {
      return originalSync.call(fileSystem, target, options);
    } catch (error) {
      if (!recursiveOptions(options) || !['ENOENT', 'EPERM', 'EEXIST'].includes(error.code)) throw error;
      try {
        return makeLevelsSync(fileSystem, target, options.mode, originalSync);
      } catch {
        throw error;
      }
    }
  };
  patchedSync.gteMkdirFix = true;

  const patchedAsync = function mkdir(target, options, callback) {
    if (typeof options === 'function') return originalAsync.call(fileSystem, target, options);
    return originalAsync.call(fileSystem, target, options, (error, made) => {
      if (!error || !recursiveOptions(options) || !['ENOENT', 'EPERM', 'EEXIST'].includes(error.code)) {
        callback(error, made);
        return;
      }
      let fixed;
      try {
        fixed = makeLevelsSync(fileSystem, target, options.mode, originalSync);
      } catch {
        callback(error);
        return;
      }
      callback(null, fixed);
    });
  };

  const patchedPromise = async function mkdir(target, options) {
    try {
      return await originalPromise.call(fileSystem.promises, target, options);
    } catch (error) {
      if (!recursiveOptions(options) || !['ENOENT', 'EPERM', 'EEXIST'].includes(error.code)) throw error;
      try {
        return makeLevelsSync(fileSystem, target, options.mode, originalSync);
      } catch {
        throw error;
      }
    }
  };

  fileSystem.mkdirSync = patchedSync;
  fileSystem.mkdir = patchedAsync;
  fileSystem.promises.mkdir = patchedPromise;
  return true;
}

module.exports = { install, missingLevels };
