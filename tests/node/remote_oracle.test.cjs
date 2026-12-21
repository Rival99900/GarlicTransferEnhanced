const test = require('node:test');
const assert = require('node:assert/strict');
const http = require('node:http');
const net = require('node:net');
const { startRemoteOracle, stopRemoteOracle, neverSent } = require('../../electron/remote_oracle.cjs');

test('remote oracle submits and reads a job with its read token', async t => {
  const requests = [];
  const result = {
    key1: '11'.repeat(16), key2: '22'.repeat(16), nonce1: '33'.repeat(4), nonce2: '44'.repeat(4),
  };
  const server = http.createServer((request, response) => {
    requests.push({ method: request.method, url: request.url, jobToken: request.headers['x-job-token'] });
    request.resume();
    request.on('end', () => {
      response.setHeader('Content-Type', 'application/json');
      if (request.method === 'POST') response.end(JSON.stringify({ job_id: 'ppr-job', job_token: 'read-secret' }));
      else if (request.url.endsWith('/result')) response.end(JSON.stringify(result));
      else response.end(JSON.stringify({ status: 'done', logs: [] }));
    });
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const logs = [];
  const relay = await startRemoteOracle({
    serverUrl: `http://127.0.0.1:${server.address().port}`, workerKey: 'worker-key', onLog: message => logs.push(message),
  });
  t.after(() => {
    stopRemoteOracle(relay);
    server.closeAllConnections();
    server.close();
  });
  const socket = net.createConnection({ host: '127.0.0.1', port: relay.port });
  const chunks = [];
  socket.on('data', chunk => chunks.push(chunk));
  socket.write(Buffer.alloc(32, 7));
  await new Promise((resolve, reject) => {
    socket.once('end', resolve);
    socket.once('error', reject);
  });
  assert.equal(Buffer.concat(chunks).toString('hex'), '11'.repeat(16) + '22'.repeat(16) + '33'.repeat(4) + '44'.repeat(4), logs.join('\n'));
  assert.equal(requests.length, 3);
  assert.deepEqual(requests.slice(1).map(request => request.jobToken), ['read-secret', 'read-secret']);
});


test('remote oracle emits each worker log once across status polls', async t => {
  const result = {
    key1: '11'.repeat(16), key2: '22'.repeat(16), nonce1: '33'.repeat(4), nonce2: '44'.repeat(4),
  };
  let statusPolls = 0;
  const server = http.createServer((request, response) => {
    request.resume();
    request.on('end', () => {
      response.setHeader('Content-Type', 'application/json');
      if (request.method === 'POST') {
        response.end(JSON.stringify({ job_id: 'ppr-job', job_token: 'read-secret' }));
      } else if (request.url.endsWith('/result')) {
        response.end(JSON.stringify(result));
      } else {
        statusPolls++;
        const done = statusPolls > 1;
        response.end(JSON.stringify({
          status: done ? 'done' : 'queued',
          queue_position: done ? 0 : 3,
          queue_total: done ? 0 : 9,
          logs: done
            ? [{ msg: 'Deriving PPR with GarlicSaves' }, { msg: 'PPR derivation complete' }]
            : [{ msg: 'Deriving PPR with GarlicSaves' }],
        }));
      }
    });
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const logs = [];
  const relay = await startRemoteOracle({
    serverUrl: `http://127.0.0.1:${server.address().port}`, workerKey: 'worker-key', onLog: message => logs.push(message),
  });
  t.after(() => {
    stopRemoteOracle(relay);
    server.closeAllConnections();
    server.close();
  });
  const socket = net.createConnection({ host: '127.0.0.1', port: relay.port });
  socket.on('data', () => {});
  socket.write(Buffer.alloc(32, 7));
  await new Promise((resolve, reject) => {
    socket.once('end', resolve);
    socket.once('error', reject);
  });
  assert.equal(logs.filter(message => message.includes('Deriving PPR with GarlicSaves')).length, 1, logs.join('\n'));
  assert.equal(logs.filter(message => message.includes('PPR derivation complete')).length, 1, logs.join('\n'));
  assert.equal(logs.filter(message => message.includes('Queue position 3 of 9')).length, 1, logs.join('\n'));
});

// Helpers for the retry tests: a scripted HTOS server and one PPR request.
const RESULT = { key1: '11'.repeat(16), key2: '22'.repeat(16), nonce1: '33'.repeat(4), nonce2: '44'.repeat(4) };
const FAST = { baseDelayMs: 5, pollMs: 5, deadlineMs: 2000 };

async function scriptedOracle(t, handler, retry = FAST) {
  const requests = [];
  const server = http.createServer((request, response) => {
    request.resume();
    request.on('end', () => {
      requests.push(`${request.method} ${request.url}`);
      const [status, body, type = 'application/json'] = handler(request, requests.length);
      response.writeHead(status, { 'Content-Type': type });
      response.end(typeof body === 'string' ? body : JSON.stringify(body));
    });
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const logs = [];
  const relay = await startRemoteOracle({
    serverUrl: `http://127.0.0.1:${server.address().port}`, workerKey: 'worker-key', onLog: message => logs.push(message), retry,
  });
  t.after(() => {
    stopRemoteOracle(relay);
    server.closeAllConnections();
    server.close();
  });
  return { relay, requests, logs };
}

async function derive(port) {
  const socket = net.createConnection({ host: '127.0.0.1', port });
  const chunks = [];
  socket.on('data', chunk => chunks.push(chunk));
  socket.on('error', () => {});
  socket.write(Buffer.alloc(32, 7));
  await new Promise(resolve => socket.once('close', resolve));
  return Buffer.concat(chunks);
}

const HTML_500 = '<!doctype html><html><head><title>500 Internal Server Error</title></head><body><h1>Oops</h1></body></html>';

test('remote oracle retries a status poll after a transient gateway error', async t => {
  let polls = 0;
  const { relay, logs } = await scriptedOracle(t, request => {
    if (request.method === 'POST') return [200, { job_id: 'job', job_token: 'token' }];
    if (request.url.endsWith('/result')) return [200, RESULT];
    polls++;
    return polls === 1 ? [502, '<html><head><title>502 Bad Gateway</title></head></html>', 'text/html'] : [200, { status: 'done', logs: [] }];
  });
  const answer = await derive(relay.port);
  assert.equal(answer.length, 40, logs.join('\n'));
  assert.ok(logs.some(line => /job status: HTTP 502, retrying/.test(line)), logs.join('\n'));
});

test('remote oracle does not resubmit after a server error and shortens HTML pages', async t => {
  const { relay, requests, logs } = await scriptedOracle(t, () => [500, HTML_500, 'text/html']);
  assert.equal((await derive(relay.port)).length, 0);
  assert.deepEqual(requests, ['POST /api/v1/jobs']);
  const error = logs.find(line => line.startsWith('[oracle] HTOS'));
  assert.equal(error, '[oracle] HTOS returned a non-JSON response (500): 500 Internal Server Error');
});

test('remote oracle resubmits a job the gateway never forwarded', async t => {
  const { relay, requests } = await scriptedOracle(t, (request, count) => {
    if (request.method === 'POST') return count === 1 ? [503, { error: 'busy' }] : [200, { job_id: 'job', job_token: 'token' }];
    if (request.url.endsWith('/result')) return [200, RESULT];
    return [200, { status: 'done', logs: [] }];
  });
  assert.equal((await derive(relay.port)).length, 40);
  assert.deepEqual(requests.filter(line => line.startsWith('POST')).length, 2);
});

test('remote oracle reports a timeout instead of reading an unfinished result', async t => {
  const { relay, requests, logs } = await scriptedOracle(t, request => {
    if (request.method === 'POST') return [200, { job_id: 'job', job_token: 'token' }];
    return [200, { status: 'queued', queue_position: 3, queue_total: 9, logs: [] }];
  }, { ...FAST, deadlineMs: 60 });
  assert.equal((await derive(relay.port)).length, 0);
  assert.equal(requests.some(line => line.endsWith('/result')), false);
  assert.ok(logs.some(line => /No volunteer worker finished the derivation/.test(line)), logs.join('\n'));
});

test('remote oracle stops polling once the relay is stopped', async t => {
  const { relay, requests } = await scriptedOracle(t, request => {
    if (request.method === 'POST') return [200, { job_id: 'job', job_token: 'token' }];
    return [200, { status: 'queued', logs: [] }];
  }, { ...FAST, deadlineMs: 10000 });
  setTimeout(() => stopRemoteOracle(relay), 40);
  await derive(relay.port);
  await new Promise(resolve => setTimeout(resolve, 60));
  const seen = requests.length;
  await new Promise(resolve => setTimeout(resolve, 100));
  assert.ok(requests.length <= seen + 1, `still polling: ${seen} -> ${requests.length}`);
});

test('a job submission is repeated only when the request never left the PC', async () => {
  const refused = Object.assign(new TypeError('fetch failed'), { cause: { code: 'ECONNREFUSED' } });
  assert.equal(neverSent(refused), true);
  assert.equal(neverSent(new Error('net::ERR_NAME_NOT_RESOLVED')), true);
  assert.equal(neverSent(Object.assign(new Error('The operation was aborted due to timeout'), { name: 'TimeoutError' })), false);
  assert.equal(neverSent(Object.assign(new TypeError('fetch failed'), { cause: { code: 'ECONNRESET' } })), false);

  // A real refused connection: the relay retries the submission, then reports it.
  const closed = net.createServer();
  await new Promise(resolve => closed.listen(0, '127.0.0.1', resolve));
  const port = closed.address().port;
  await new Promise(resolve => closed.close(resolve));
  const logs = [];
  const relay = await startRemoteOracle({ serverUrl: `http://127.0.0.1:${port}`, workerKey: 'key', onLog: line => logs.push(line), retry: FAST });
  try {
    assert.equal((await derive(relay.port)).length, 0);
  } finally {
    stopRemoteOracle(relay);
  }
  assert.equal(logs.filter(line => /job submission: network error, retrying/.test(line)).length, 2, logs.join('\n'));
});

// GarlicTransfer Enhanced 0.5.0: a closed GarlicSaves free queue (HTTP 429)
// is waited out instead of ending the PS5 session after two quick retries.
test('remote oracle waits while the GarlicSaves free queue is closed', async t => {
  const result = {
    key1: '11'.repeat(16), key2: '22'.repeat(16), nonce1: '33'.repeat(4), nonce2: '44'.repeat(4),
  };
  let submissions = 0;
  const keys = new Set();
  const server = http.createServer((request, response) => {
    request.resume();
    request.on('end', () => {
      response.setHeader('Content-Type', 'application/json');
      if (request.method === 'POST') {
        submissions++;
        keys.add(request.headers['idempotency-key']);
        if (submissions <= 4) {
          response.statusCode = 429;
          response.end(JSON.stringify({ error: 'Free submissions are closed until volunteer workers clear the queue. Current free queue: 29.' }));
        } else {
          response.end(JSON.stringify({ job_id: 'ppr-job', job_token: 'read-secret' }));
        }
      } else if (request.url.endsWith('/result')) response.end(JSON.stringify(result));
      else response.end(JSON.stringify({ status: 'done', logs: [] }));
    });
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const logs = [];
  const relay = await startRemoteOracle({
    serverUrl: `http://127.0.0.1:${server.address().port}`, workerKey: 'worker-key', onLog: message => logs.push(message),
    retry: { baseDelayMs: 5, pauseMs: 20 },
  });
  t.after(() => {
    stopRemoteOracle(relay);
    server.closeAllConnections();
    server.close();
  });
  const socket = net.createConnection({ host: '127.0.0.1', port: relay.port });
  const chunks = [];
  socket.on('data', chunk => chunks.push(chunk));
  socket.write(Buffer.alloc(32, 7));
  await new Promise((resolve, reject) => {
    socket.once('end', resolve);
    socket.once('error', reject);
  });
  assert.equal(Buffer.concat(chunks).length, 40, logs.join('\n'));
  assert.equal(submissions, 5);
  assert.equal(keys.size, 1, 'every submission of one derivation carries the same Idempotency-Key');
  assert.ok(logs.some(line => /not taking free jobs right now .*Trying again in 0 s/.test(line)), logs.join('\n'));
});

test('remote oracle names a closed queue when its wait runs out', async t => {
  const server = http.createServer((request, response) => {
    request.resume();
    request.on('end', () => {
      response.statusCode = 429;
      response.setHeader('Content-Type', 'application/json');
      response.end(JSON.stringify({ error: 'Free submissions are closed until volunteer workers clear the queue.' }));
    });
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const logs = [];
  const relay = await startRemoteOracle({
    serverUrl: `http://127.0.0.1:${server.address().port}`, workerKey: 'worker-key', onLog: message => logs.push(message),
    retry: { baseDelayMs: 5, pauseMs: 30 }, waitMs: 200,
  });
  t.after(() => {
    stopRemoteOracle(relay);
    server.closeAllConnections();
    server.close();
  });
  const socket = net.createConnection({ host: '127.0.0.1', port: relay.port });
  socket.on('data', () => {});
  socket.write(Buffer.alloc(32, 7));
  await new Promise(resolve => socket.once('close', resolve));
  assert.match(relay.lastError, /GarlicSaves did not take the job within 0 minutes .*Free submissions are closed/);
  assert.match(logs.at(-1), /^\[oracle\] GarlicSaves did not take the job/);
});

// GarlicTransfer Enhanced 0.5.1: a suspended free queue stops the wait at once.
test('remote oracle stops at once when GarlicSaves says the free queue is suspended', async t => {
  const { relay, requests, logs } = await scriptedOracle(t, () => [429, { error: 'The free queue is suspended until further notice. Paid services remain operational.' }],
    { ...FAST, pauseMs: 60000, deadlineMs: 600000 });
  const started = Date.now();
  await derive(relay.port);
  assert.ok(Date.now() - started < 5000, 'no 60 s pause');
  assert.equal(requests.filter(line => line.startsWith('POST')).length, 1);
  assert.match(relay.lastError, /closed its free queue until further notice/);
  assert.ok(!logs.some(line => /Trying again in/.test(line)), logs.join('\n'));
});

test('remote oracle stops when the statistics show a suspended queue, and waits for a full one', async t => {
  const suspended = await scriptedOracle(t, () => [429, { error: 'Free submissions are closed.' }],
    { ...FAST, pauseMs: 60000, deadlineMs: 600000, freeQueueSuspended: async () => true });
  await derive(suspended.relay.port);
  assert.match(suspended.relay.lastError, /closed its free queue/);
  let asked = 0;
  const full = await scriptedOracle(t, (request, count) => (count <= 3 ? [429, { error: 'Free submissions are closed.' }]
    : request.method === 'POST' ? [200, { job_id: 'job', job_token: 'token' }]
      : request.url.endsWith('/result') ? [200, RESULT] : [200, { status: 'done' }]),
  { ...FAST, pauseMs: 5, freeQueueSuspended: async () => { asked++; return false; } });
  assert.equal((await derive(full.relay.port)).length, 40);
  assert.equal(asked, 1);
});

test('a full queue in its cooldown that says "priority only" is waited for, not read as closed (#112)', async t => {
  const message = 'The free queue is full. Priority members only until it reopens in 6 minutes.';
  const { relay, requests, logs } = await scriptedOracle(t, (request, count) => (count <= 2 ? [429, { error: message }]
    : request.method === 'POST' ? [200, { job_id: 'job', job_token: 'token' }]
      : request.url.endsWith('/result') ? [200, RESULT] : [200, { status: 'done' }]),
  { ...FAST, pauseMs: 5 });
  assert.equal((await derive(relay.port)).length, 40, logs.join('\n'));
  assert.ok(requests.filter(line => line.startsWith('POST')).length >= 2);
  assert.ok(!logs.some(line => /until further notice/.test(line)), logs.join('\n'));
});

test('a stop on a closed free queue keeps GarlicSaves\' own words in the log', async t => {
  const { relay, logs } = await scriptedOracle(t, () => [429, { error: 'Free queue suspended for maintenance.' }],
    { ...FAST, pauseMs: 60000, deadlineMs: 600000 });
  await derive(relay.port);
  assert.ok(logs.some(line => line === '[oracle] GarlicSaves said: Free queue suspended for maintenance.'), logs.join('\n'));
});

// 15/12/2026: the free queue is back with 50 jobs a day per user; past it, no waiting.
test('remote oracle stops at once when the free jobs of the day are used', async t => {
  const { relay, requests, logs } = await scriptedOracle(t, () => [429, { error: 'Daily limit reached: 50 jobs per day.' }],
    { ...FAST, pauseMs: 60000, deadlineMs: 600000 });
  const started = Date.now();
  await derive(relay.port);
  assert.ok(Date.now() - started < 5000, 'no 60 s pause');
  assert.equal(requests.filter(line => line.startsWith('POST')).length, 1);
  assert.match(relay.lastError, /free GarlicSaves jobs for today \(50 a day per user\)/);
  assert.ok(!logs.some(line => /Trying again in/.test(line)), logs.join('\n'));
});

test('a GarlicSaves job that waits without news still says so', async t => {
  let polls = 0;
  const { relay, logs } = await scriptedOracle(t, request => {
    if (request.method === 'POST') return [200, { job_id: 'ppr-job', job_token: 'read-secret' }];
    if (request.url.endsWith('/result')) return [200, RESULT];
    polls++;
    return [200, polls < 30 ? { status: 'running', logs: [] } : { status: 'done', logs: [] }];
  }, { ...FAST, pollMs: 10, noteMs: 100 });
  const keys = await derive(relay.port);
  assert.equal(keys.length, 40, logs.join('\n'));
  assert.ok(logs.includes('[oracle] still waiting for GarlicSaves (running)'), logs.join('\n'));
});
