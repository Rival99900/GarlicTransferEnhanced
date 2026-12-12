const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const afterPack = require('../../build/after_pack.cjs');

// GarlicTransfer Enhanced 0.5.0: the WebGPU-only DirectX compiler is left
// out of the Windows builds, and only of them.
test('afterPack removes the WebGPU shader compiler from Windows builds only', async t => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-afterpack-'));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  for (const name of [...afterPack.WEBGPU_ONLY, 'd3dcompiler_47.dll', 'GarlicTransferEnhanced.exe']) {
    fs.writeFileSync(path.join(folder, name), 'x');
  }
  await afterPack({ electronPlatformName: 'linux', appOutDir: folder });
  assert.ok(fs.existsSync(path.join(folder, 'dxcompiler.dll')));
  await afterPack({ electronPlatformName: 'win32', appOutDir: folder });
  assert.deepEqual(fs.readdirSync(folder).sort(), ['GarlicTransferEnhanced.exe', 'd3dcompiler_47.dll']);
});
