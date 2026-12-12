// Waiting time in the GarlicSaves queue. Added by GarlicTransfer Enhanced 0.5.0.
//
// GarlicSaves says where a job stands in its queue ("position 12 of 40") but
// not how long that takes. The estimate comes from how fast the position
// went down since the job was queued: positions left ÷ positions per minute.
// It needs at least two moves and a minute of watching, and stays an
// "about" figure: one slow job ahead changes it.

const MIN_WATCH_MS = 60 * 1000;

// Function = Queue Estimate
function createQueueEstimate({ now = Date.now } = {}) {
  let first = null;
  let moves = 0;
  let lastPosition = 0;
  // Returns the minutes left (a whole number, 1 at least) or null.
  function update(position) {
    const value = Number(position);
    if (!Number.isSafeInteger(value) || value < 1) return null;
    const time = now();
    if (!first || value > first.position) {
      first = { position: value, time };
      moves = 0;
    } else if (value !== lastPosition) {
      moves += 1;
    }
    lastPosition = value;
    const elapsed = time - first.time;
    const advanced = first.position - value;
    if (moves < 2 || advanced < 1 || elapsed < MIN_WATCH_MS) return null;
    const perMinute = advanced / (elapsed / 60000);
    return Math.max(1, Math.round(value / perMinute));
  }
  return { update };
}

// Function = Queue Line
// "[oracle] Queue position 12 of 40" plus ", about 3 min left" when known.
function queueLine(position, total, minutes) {
  const base = `[oracle] Queue position ${position} of ${total}`;
  return Number.isSafeInteger(minutes) ? `${base}, about ${minutes} min left` : base;
}

module.exports = { createQueueEstimate, queueLine, MIN_WATCH_MS };
