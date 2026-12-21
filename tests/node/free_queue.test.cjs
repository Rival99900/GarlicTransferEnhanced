// GarlicTransfer Enhanced 0.5.1: telling a suspended GarlicSaves free queue
// from a full one (electron/enhanced/free_queue.cjs).
const test = require('node:test');
const assert = require('node:assert/strict');
const { suspendedMessage, suspendedFromStats, freeQueueState, createFreeQueueGate, SUSPENDED, CLOSED, dailyLimitMessage, fullMessage } = require('../../electron/enhanced/free_queue.cjs');

test('a suspension message is told apart from a full or busy queue', () => {
  for (const text of [
    'The free queue is suspended until further notice.',
    'Free queue suspended',
    'GarlicSaves returned HTTP 403: free jobs are paused for now',
    'Free submissions are disabled at this time.',
    'Priority members only',
    'This queue is only for supporters.',
  ]) assert.equal(suspendedMessage(text), true, text);
  for (const text of [
    'Free submissions are closed until volunteer workers clear the queue. Current free queue: 29.',
    'HTTP 429: Too many requests',
    'HTTP 503: Service Unavailable',
    'The operation was aborted due to timeout',
    '',
    undefined,
  ]) assert.equal(suspendedMessage(text), false, String(text));
});

test('the free queue is open, closed, full or unknown', () => {
  assert.equal(freeQueueState({ freeQueueClosed: false, freeQueued: 12 }), 'open');
  assert.equal(freeQueueState({ freeQueueClosed: true, freeQueued: 0 }), 'closed');
  assert.equal(freeQueueState({ freeQueueClosed: true, freeQueued: 480 }), 'full');
  assert.equal(freeQueueState({ error: 'offline' }), 'unknown');
  assert.equal(freeQueueState(null), 'unknown');
});

test('only a closed and empty free queue counts as closed', () => {
  assert.equal(suspendedFromStats({ freeQueueClosed: true, freeQueued: 0 }), true);
  assert.equal(suspendedFromStats({ freeQueueClosed: true, freeQueued: 480 }), false);
  assert.equal(suspendedFromStats({ freeQueueClosed: false, freeQueued: 0 }), false);
  assert.equal(suspendedFromStats({ freeQueueClosed: null, freeQueued: null }), false);
  assert.equal(suspendedFromStats(null), false);
});

test('the gate never stops a Priority Queue member, and lets everything else go on a reading problem', async () => {
  const closed = async () => ({ freeQueueClosed: true, freeQueued: 0 });
  const member = async () => ({ state: 'ok', membership: { state: 'active' } });
  const free = async () => ({ state: 'ok', membership: { state: 'none' } });
  assert.deepEqual(await createFreeQueueGate({ readStats: closed, readPriority: free }).check(), { suspended: true, reason: 'stats' });
  assert.equal((await createFreeQueueGate({ readStats: closed, readPriority: member }).check()).suspended, false);
  assert.equal((await createFreeQueueGate({ readStats: async () => { throw new Error('offline'); }, readPriority: free }).check()).suspended, false);
  assert.equal((await createFreeQueueGate({ readStats: () => new Promise(() => {}), readPriority: free, timeoutMs: 20 }).check()).suspended, false);
  assert.equal((await createFreeQueueGate({ readStats: closed, readPriority: async () => ({ state: 'unavailable' }) }).check()).suspended, true);
  assert.match(CLOSED, /closed its free queue.*Priority Queue subscription or a jailbroken PS5/);
  assert.equal(SUSPENDED, CLOSED);
});

test('a daily-limit answer is told apart from a busy queue', () => {
  for (const text of ['Daily limit reached (50 jobs per day).', 'You have reached your free job limit for today.',
    'Free quota per day exceeded', 'limit: 50 jobs per 24h']) assert.ok(dailyLimitMessage(text), text);
  for (const text of ['Free submissions are closed', 'queue is full', 'Too many requests', '', null]) assert.ok(!dailyLimitMessage(text), String(text));
});

test('a full queue in its cooldown is not read as closed, even when it says priority only (#112)', () => {
  for (const text of [
    'The free queue is full. Priority members only until it reopens in 6 minutes.',
    'Free queue is in cooldown (priority only). Try again in 5 minutes.',
    'Free queue is full (500 jobs). Wait until the queue drops below 500 or use Priority.',
  ]) {
    assert.equal(fullMessage(text), true, text);
    assert.equal(suspendedMessage(text), false, text);
  }
  assert.equal(suspendedMessage('Priority members only'), true);
  assert.equal(freeQueueState({ freeQueueClosed: true, freeQueued: 0, freeQueueCooldown: true }), 'full');
  assert.equal(freeQueueState({ freeQueueClosed: true, freeQueued: 0, freeQueueReopenIn: 240 }), 'full');
  assert.equal(suspendedFromStats({ freeQueueClosed: true, freeQueued: 0, freeQueueCooldown: true }), false);
});
