// ESLint flat config for the desktop app (npm run lint).
// The renderer's classic <script> files share globals: their undefined-name
// check runs on the joined scripts in scripts/check-renderer-globals.cjs.
import js from '@eslint/js';
import globals from 'globals';

export default [
  {
    ignores: [
      'node_modules/**', 'dist/**', 'android/**', 'ios/**', 'poc/**',
      'build/windows-python/**', 'build/python/**', 'examples/**', 'skin-template/**',
    ],
  },
  js.configs.recommended,
  {
    files: ['**/*.cjs'],
    languageOptions: { ecmaVersion: 2023, sourceType: 'commonjs', globals: { ...globals.node } },
  },
  {
    files: ['**/*.mjs'],
    languageOptions: { ecmaVersion: 2023, sourceType: 'module', globals: { ...globals.node } },
  },
  {
    rules: {
      'no-unused-vars': ['warn', { args: 'none', caughtErrors: 'none' }],
      'no-empty': ['error', { allowEmptyCatch: true }],
      // Byte and protocol parsers match control characters on purpose.
      'no-control-regex': 'off',
      // Style rules left to upstream's habits, so merges stay small.
      'no-useless-escape': 'off',
      'no-regex-spaces': 'off',
      'no-ex-assign': 'off',
    },
  },
  {
    // Classic renderer scripts (some also load in Node tests). Their globals
    // are shared between files, see scripts/check-renderer-globals.cjs.
    files: ['electron/**/*.js', 'electron/archive_name.cjs', 'tests/fixtures/**/*.js', '*.js'],
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
    rules: {
      'no-undef': 'off',
      'no-redeclare': ['error', { builtinGlobals: false }],
      'no-unused-vars': ['warn', { vars: 'local', args: 'none', caughtErrors: 'none' }],
    },
  },
  {
    files: ['electron/**/*.js', 'tests/fixtures/**/*.js', '*.js'],
    languageOptions: { ecmaVersion: 2023, sourceType: 'script' },
  },
];
