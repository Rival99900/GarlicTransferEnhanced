// GarlicTransfer Enhanced 0.5.0: window size and position kept between launches.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { EventEmitter } = require('node:events');
const { readState, trackWindow, DEFAULT, MIN } = require('../../electron/enhanced/window_state.cjs');

const SCREEN = { x: 0, y: 0, width: 1920, height: 1040 };
const tmp = () => fs.mkdtempSync(path.join(os.tmpdir(), 'gte-window-'));

test('no saved state: the default size, centered (no x/y)', () => {
  const dir = tmp();
  try {
    assert.deepEqual(readState(path.join(dir, 'window-state.json'), [SCREEN]), { ...DEFAULT, maximized: false, zoom: 1 });
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('a saved position on a screen is kept; one on an unplugged screen is dropped', () => {
  const dir = tmp(), file = path.join(dir, 'window-state.json');
  try {
    fs.writeFileSync(file, JSON.stringify({ x: 200, y: 100, width: 1200, height: 800, maximized: true }));
    assert.deepEqual(readState(file, [SCREEN]), { x: 200, y: 100, width: 1200, height: 800, maximized: true, zoom: 1 });
    fs.writeFileSync(file, JSON.stringify({ x: 2500, y: 100, width: 1200, height: 800 }));
    assert.deepEqual(readState(file, [SCREEN]), { width: 1200, height: 800, maximized: false, zoom: 1 }, 'second monitor gone');
    fs.writeFileSync(file, JSON.stringify({ x: 0, y: -400, width: 1200, height: 800 }));
    assert.equal(readState(file, [SCREEN]).x, undefined, 'title bar above the screen');
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('sizes stay between the minimum and the screen, and a broken file is ignored', () => {
  const dir = tmp(), file = path.join(dir, 'window-state.json');
  try {
    fs.writeFileSync(file, JSON.stringify({ width: 300, height: 5000 }));
    assert.deepEqual(readState(file, [SCREEN]), { width: MIN.width, height: SCREEN.height, maximized: false, zoom: 1 });
    fs.writeFileSync(file, '{not json');
    assert.deepEqual(readState(file, [SCREEN]), { ...DEFAULT, maximized: false, zoom: 1 });
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('moving, resizing and closing save the normal bounds and the maximized flag', () => {
  const dir = tmp(), file = path.join(dir, 'sub', 'window-state.json');
  try {
    const window = new EventEmitter();
    let maximized = false;
    window.isMaximized = () => maximized;
    window.isMinimized = () => false;
    window.getBounds = () => ({ x: 10, y: 20, width: 1100, height: 700 });
    const timers = [];
    trackWindow(window, file, { setTimer: fn => { timers.push(fn); return timers.length; }, clearTimer: () => {} });
    window.emit('resize');
    timers.at(-1)();
    assert.deepEqual(JSON.parse(fs.readFileSync(file, 'utf8')), { x: 10, y: 20, width: 1100, height: 700, maximized: false, zoom: 1 });
    maximized = true;
    window.getBounds = () => ({ x: 0, y: 0, width: 1920, height: 1040 });
    window.emit('close');
    assert.deepEqual(JSON.parse(fs.readFileSync(file, 'utf8')), { x: 10, y: 20, width: 1100, height: 700, maximized: true, zoom: 1 },
      'maximized: the normal size of before is kept for later');
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('the interface size is one of four steps, applied with a larger minimum window and saved', () => {
  const dir = tmp(), file = path.join(dir, 'window-state.json');
  try {
    fs.writeFileSync(file, JSON.stringify({ width: 1200, height: 800, zoom: 3 }));
    assert.equal(readState(file, [SCREEN]).zoom, 1, 'an unknown zoom is ignored');
    const window = new EventEmitter();
    const calls = [];
    window.webContents = Object.assign(new EventEmitter(), { setZoomFactor: value => calls.push(['zoom', value]) });
    window.setMinimumSize = (width, height) => calls.push(['min', width, height]);
    window.isMaximized = () => false;
    window.isMinimized = () => false;
    window.getBounds = () => ({ x: 10, y: 20, width: 1300, height: 900 });
    const timers = [];
    const tracker = trackWindow(window, file, { zoom: 1.1, setTimer: fn => { timers.push(fn); return 1; }, clearTimer: () => {} });
    window.webContents.emit('did-finish-load');
    assert.deepEqual(calls, [['zoom', 1.1], ['min', 1100, 748]]);
    assert.equal(tracker.setZoom(2), 1.1, 'not a step: unchanged');
    assert.equal(tracker.setZoom(1.25), 1.25);
    timers.at(-1)();
    assert.equal(JSON.parse(fs.readFileSync(file, 'utf8')).zoom, 1.25);
    assert.deepEqual(calls.at(-1), ['min', 1250, 850]);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});
