// Upload watchdog. Added by GarlicTransfer Enhanced.
//
// Once the PS5 has connected for an upload, dt_source writes a line for every
// step and every chunk it sends. When the PS5 stops answering before any save
// data is sent (it skips a save it already has, it shows an error, or it waits
// for the player to confirm the copy), the backend stays silent and the app
// used to wait without saying anything. This watch warns after a minute of
// silence and stops the upload after a few minutes (3, 6 or 10, or never:
// since upstream #85 the backend has no socket timeout of its own).
//
// Silence while GarlicSaves derives the keys is not the PS5's doing: `busy()`
// returns true then and the timer starts again when it is done.

const WARN_MS = 60 * 1000;
const STOP_MS = 6 * 60 * 1000;
const CHECK_MS = 5 * 1000;

// Function = Upload Stop Ms
// The choice in Settings → Advanced connection settings: 3, 6 or 10 minutes,
// or 0 for never (only the warning is shown). Anything else = 6 minutes.
function uploadStopMs(minutes) {
  if (minutes === null || minutes === undefined || minutes === '') return STOP_MS;
  const value = Number(minutes);
  if (value === 0) return Infinity;
  return [3, 6, 10].includes(value) ? value * 60 * 1000 : STOP_MS;
}

// Function = Upload Watch
function createUploadWatch({ onWarn, onStop, busy = () => false, now = Date.now,
  setTimer = setInterval, clearTimer = clearInterval, warnMs = WARN_MS, stopMs = STOP_MS, checkMs = CHECK_MS } = {}) {
  let timer = null;
  let last = 0;
  let warned = false;

  function check() {
    if (!timer) return;
    if (busy()) {
      last = now();
      return;
    }
    const silent = now() - last;
    if (silent >= stopMs) {
      stop();
      onStop?.(silent);
    } else if (!warned && silent >= warnMs) {
      warned = true;
      onWarn?.(silent);
    }
  }

  // Starts watching (again) from now.
  function start() {
    last = now();
    warned = false;
    if (!timer) timer = setTimer(check, checkMs);
  }

  // The backend wrote something: the PS5 is still talking.
  function touch() {
    last = now();
    warned = false;
  }

  function stop() {
    if (timer) clearTimer(timer);
    timer = null;
  }

  return { start, touch, stop, check, running: () => Boolean(timer) };
}

module.exports = { createUploadWatch, uploadStopMs, WARN_MS, STOP_MS };
