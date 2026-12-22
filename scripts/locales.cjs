// Loads every language of the built interface in Node (scripts and tests).
const fs = require('node:fs');
const path = require('node:path');

const folder = path.join(__dirname, '..', 'dist', 'ui', 'locales');
// zh-CN.enhanced.js adds to zh-CN.js.
for (const file of fs.readdirSync(folder).sort((a, b) => a.length - b.length || (a < b ? -1 : 1))) require(path.join(folder, file));
