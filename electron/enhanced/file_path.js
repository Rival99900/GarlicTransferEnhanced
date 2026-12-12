// Local path of dropped files. Added by GarlicTransfer Enhanced 0.5.0.
//
// Electron 32 removed File.path, which every drop zone of the app reads
// (Upload, Encrypt Your Save, Decrypt another save, ReRegion keystone,
// workspace files). Before the page's own drop handlers run, this gives each
// dropped file its path again, from webUtils.getPathForFile in the preload.
// DataTransfer.files is the same FileList object during one drop, so the
// handlers see the added property.
(function (root) {
  'use strict';
  const api = root.garlicEnhanced;
  if (!api || typeof api.pathForFile !== 'function' || typeof root.addEventListener !== 'function') return;
  root.addEventListener('drop', event => {
    const files = event.dataTransfer?.files;
    if (!files) return;
    for (const file of Array.from(files)) {
      if (typeof file.path === 'string' && file.path) continue;
      const local = api.pathForFile(file);
      if (local) {
        try { Object.defineProperty(file, 'path', { value: local, configurable: true }); } catch { /* frozen: leave it */ }
      }
    }
  }, true);
})(typeof window !== 'undefined' ? window : globalThis);
