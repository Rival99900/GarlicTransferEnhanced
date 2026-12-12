const pkg = require('../package.json');

module.exports = {
  ...pkg.build,
  beforePack: './build/check_macos_python.cjs',
  extraResources: [
    ...(pkg.build.extraResources || []).filter(resource => resource.to !== 'python'),
    { from: 'build/macos-python', to: 'python', filter: ['**/*', '!**/__pycache__/**', '!**/*.pyc'] },
  ],
  mac: {
    ...pkg.build.mac,
    // electron-builder 26 only calls the signing hook (build/mac-sign.cjs)
    // when it has an identity: with no Developer ID certificate it left the
    // app unsigned ("code object is not signed at all"), and macOS Local
    // Network privacy then ignores the app. "-" asks for an ad hoc signature.
    identity: '-',
    // Both per-architecture Python trees are intentionally identical in the
    // two Electron inputs. Preserve them instead of trying to lipo them again.
    x64ArchFiles: 'Contents/Resources/python/**',
  },
};
