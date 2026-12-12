// electron-builder afterPack hook. Added by GarlicTransfer Enhanced 0.5.0.
//
// Electron 33 and later ship the DirectX shader compiler (dxcompiler.dll,
// dxil.dll, about 25 MB) for WebGPU on Windows. The app draws no WebGPU
// content: Chromium only loads these files when a page asks for WebGPU, so
// they are left out of the Windows builds to keep the downloads smaller.
const fs = require('node:fs');
const path = require('node:path');

const WEBGPU_ONLY = ['dxcompiler.dll', 'dxil.dll'];

async function afterPack(context) {
  if (context.electronPlatformName !== 'win32') return;
  for (const name of WEBGPU_ONLY) {
    const file = path.join(context.appOutDir, name);
    if (fs.existsSync(file)) fs.rmSync(file);
  }
}

module.exports = afterPack;
module.exports.default = afterPack;
module.exports.WEBGPU_ONLY = WEBGPU_ONLY;
