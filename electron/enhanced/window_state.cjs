// Window size and position, kept between launches. Added by GarlicTransfer
// Enhanced 0.5.0.
//
// window-state.json in the data folder holds the last normal bounds and
// whether the window was maximized. A position that no screen shows any
// more (a monitor unplugged) is dropped, so the window opens centered on the
// main screen instead of off screen.

const fs = require('node:fs');
const path = require('node:path');

const DEFAULT = { width: 1380, height: 900 };
// Interface size (Settings → Language card): 90 %, 100 %, 110 % or 125 %.
const ZOOMS = [0.9, 1, 1.1, 1.25];
const MIN = { width: 1000, height: 680 };
// At least this much of the title bar has to be on a screen to keep x/y.
const VISIBLE = 120;

// Function = Valid Number
const whole = value => Number.isFinite(value) && Math.abs(value) < 100000 ? Math.round(value) : null;

// Function = Read State
// Returns { width, height, x?, y?, maximized } from the saved file, checked
// against the screens' work areas ({ x, y, width, height } each).
function readState(file, workAreas = []) {
  let saved = {};
  try { saved = JSON.parse(fs.readFileSync(file, 'utf8')) || {}; } catch { saved = {}; }
  const largest = workAreas.reduce((best, area) => Math.max(best, area.width * area.height), 0);
  const fitArea = workAreas.find(area => area.width * area.height === largest);
  let width = whole(saved.width) ?? DEFAULT.width;
  let height = whole(saved.height) ?? DEFAULT.height;
  width = Math.max(MIN.width, fitArea ? Math.min(width, fitArea.width) : width);
  height = Math.max(MIN.height, fitArea ? Math.min(height, fitArea.height) : height);
  const state = { width, height, maximized: saved.maximized === true, zoom: ZOOMS.includes(saved.zoom) ? saved.zoom : 1 };
  const x = whole(saved.x), y = whole(saved.y);
  if (x !== null && y !== null && workAreas.some(area => onScreen({ x, y, width }, area))) {
    state.x = x;
    state.y = y;
  }
  return state;
}

// Function = On Screen
function onScreen(bounds, area) {
  const left = Math.max(bounds.x, area.x);
  const right = Math.min(bounds.x + bounds.width, area.x + area.width);
  const top = bounds.y;
  return right - left >= VISIBLE && top >= area.y && top < area.y + area.height - 40;
}

// Function = Track Window
// Saves the state when the window moves, resizes, is (un)maximized or closes.
// Writes are grouped (one per second at most) and errors are ignored: a lost
// window size is not worth an error box.
function trackWindow(window, file, { setTimer = setTimeout, clearTimer = clearTimeout, zoom = 1 } = {}) {
  let timer = null;
  let normal = null;
  let currentZoom = ZOOMS.includes(zoom) ? zoom : 1;
  const save = () => {
    timer = null;
    try {
      if (!window.isDestroyed?.() && !window.isMaximized() && !window.isMinimized() && !window.isFullScreen?.()) normal = window.getBounds();
      const bounds = normal || window.getNormalBounds?.() || window.getBounds();
      const state = { ...bounds, maximized: window.isMaximized(), zoom: currentZoom };
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(file, `${JSON.stringify(state)}\n`);
    } catch { /* ignored, see above */ }
  };
  const later = () => {
    if (timer) clearTimer(timer);
    timer = setTimer(save, 1000);
  };
  for (const event of ['resize', 'move', 'maximize', 'unmaximize']) window.on(event, later);
  window.on('close', () => {
    if (timer) clearTimer(timer);
    save();
  });
  // The page keeps at least 1000 × 680 CSS pixels whatever the zoom, so a
  // larger interface makes the smallest window larger instead of cutting text.
  const applyZoom = () => {
    try {
      window.webContents?.setZoomFactor?.(currentZoom);
      window.setMinimumSize?.(Math.round(MIN.width * currentZoom), Math.round(MIN.height * currentZoom));
    } catch { /* window closing */ }
  };
  const setZoom = value => {
    const next = Number(value);
    if (!ZOOMS.includes(next)) return currentZoom;
    currentZoom = next;
    applyZoom();
    later();
    return currentZoom;
  };
  window.webContents?.on?.('did-finish-load', applyZoom);
  return { save, setZoom, zoom: () => currentZoom };
}

module.exports = { readState, trackWindow, DEFAULT, MIN, ZOOMS };
