// GarlicTransfer Enhanced: the GarlicSaves free queue, closed or open.
//
// On 12/12/2026 GarlicSaves closed its free queue until further notice; the
// Priority Queue keeps working. A transfer used to wait up to 30 minutes for
// a free queue that is closed (Settings → Oracle), sending a job every 30
// seconds for nothing. Now:
//   - a GarlicSaves answer that says the free queue is closed stops the wait
//     at once;
//   - before a transfer opens the PS5 session, the public statistics are read:
//     a closed free queue with no job in it is closed for good, not full.
//     A Priority Queue member is never stopped.
//   - freeQueueState() tells open, closed and full apart for the live status
//     shown on Download, Upload and Help (free_queue_view.js).
// Nothing here sends a free job: the app only stops asking.

const CLOSED = 'GarlicSaves has closed its free queue until further notice. '
  + 'Transfers need a Priority Queue subscription or a jailbroken PS5 as local oracle.';
// The name of 0.5.1, kept for the callers.
const SUSPENDED = CLOSED;

// Words GarlicSaves (or a proxy in front of it) uses for a closed free queue,
// as opposed to a full or busy one.
const SUSPENDED_WORDS = /\bsuspend(?:ed|s)?\b|until further notice|free (?:queue|tier|jobs|submissions)[^.]{0,40}\b(?:paused|disabled|unavailable|not available|stopped)\b|(?:priority|supporters?|paid|subscribers?)(?: members)? only|only (?:for )?(?:priority|supporters?|paid|subscribers?)/i;

// GarlicTransfer Enhanced 0.6.0: a full free queue closes for a cooldown and
// reopens by itself (since 15/12/2026). GarlicSaves' refusal then can also say
// "priority only", which is not a closed queue: the transfer stopped with
// "closed until further notice" instead of waiting a few minutes (#112).
const FULL_WORDS = /\b(?:full|cool[- ]?down|re-?opens?|at capacity|try again in)\b/i;

// Function = Full Message
function fullMessage(text) {
  return FULL_WORDS.test(String(text || ''));
}

// GarlicSaves reopened the free queue on 15/12/2026 with a limit of 50 jobs
// per day per user. A job past that limit is refused: waiting is pointless
// until the next day, so the transfer stops at once with a plain message.
const DAILY_LIMIT = 'You have used your free GarlicSaves jobs for today (50 a day per user). '
  + 'Try again tomorrow, or use a Priority Queue subscription or a jailbroken PS5 as local oracle.';
const DAILY_LIMIT_WORDS = /\b(?:daily|per[- ]day|today|24 ?h(?:ours)?)\b[^\n]{0,60}\b(?:limit|quota|jobs?)\b|\b(?:limit|quota)\b[^\n]{0,60}\b(?:daily|per[- ]day|today|24 ?h(?:ours)?)\b/i;

// Function = Daily Limit Message
function dailyLimitMessage(text) {
  return typeof text === 'string' && DAILY_LIMIT_WORDS.test(text);
}

// Function = Suspended Message
function suspendedMessage(text) {
  return !fullMessage(text) && SUSPENDED_WORDS.test(String(text || ''));
}

// Function = Free Queue State
// 'open', 'closed' (closed and empty: GarlicSaves takes no free jobs),
// 'full' (closed because it is full: it still has jobs in it) or 'unknown'.
function freeQueueState(status) {
  if (!status || typeof status !== 'object' || status.error) return 'unknown';
  // A queue in its cooldown reopens by itself: full, even with no job left.
  const cooldown = status.freeQueueCooldown === true || (Number.isSafeInteger(status.freeQueueReopenIn) && status.freeQueueReopenIn > 0);
  if (status.freeQueueClosed === true) return status.freeQueued === 0 && !cooldown ? 'closed' : 'full';
  if (status.freeQueueClosed === false || Number.isSafeInteger(status.freeQueued)) return 'open';
  return 'unknown';
}

// Function = Suspended From Stats
// True when the free queue is closed (not merely full).
function suspendedFromStats(status) {
  return freeQueueState(status) === 'closed';
}

// Function = Priority Active
function priorityActive(account) {
  return account?.state === 'ok' && account.membership?.state === 'active';
}

// Function = Free Queue Gate
// check() → { suspended, reason }. Any reading problem lets the transfer go
// on as before: the gate never blocks on a guess.
function createFreeQueueGate({ readStats, readPriority, timeoutMs = 4000 }) {
  const within = promise => Promise.race([
    Promise.resolve().then(promise).catch(() => null),
    new Promise(resolve => setTimeout(() => resolve(null), timeoutMs)),
  ]);
  async function check() {
    const stats = await within(readStats);
    if (!suspendedFromStats(stats)) return { suspended: false, reason: '' };
    const account = await within(readPriority);
    if (priorityActive(account)) return { suspended: false, reason: 'priority' };
    return { suspended: true, reason: 'stats' };
  }
  return { check };
}

module.exports = { CLOSED, SUSPENDED, DAILY_LIMIT, dailyLimitMessage, fullMessage, freeQueueState, suspendedMessage, suspendedFromStats, priorityActive, createFreeQueueGate };
