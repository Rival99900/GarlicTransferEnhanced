// GarlicTransfer Enhanced: GarlicSaves job status reads survive short outages,
// and a long wait shows how long the job has been queued or running.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const http = require('node:http');
const { readJobStatus, runSaveJob } = require('../../electron/save_editor.cjs');
const { SaveTemps } = require('../../electron/save_temps.cjs');

async function server(t, answer) {
  const requests = [];
  const instance = http.createServer((request, response) => {
    requests.push(`${request.method} ${request.url}`);
    request.resume();
    request.on('end', () => answer(request, response, requests.length));
  });
  await new Promise(resolve => instance.listen(0, '127.0.0.1', resolve));
  t.after(async () => { instance.closeAllConnections(); await new Promise(resolve => instance.close(resolve)); });
  return { url: `http://127.0.0.1:${instance.address().port}`, requests };
}

test('a status read is tried again after HTTP 502 and a timeout, then succeeds', async t => {
  const site = await server(t, (_request, response, count) => {
    if (count === 1) { response.writeHead(502); response.end('{"error":"bad gateway"}'); return; }
    if (count === 2) return; // never answers: the request times out
    // requestMs leaves a slow CI runner (macOS) time to answer the first
    // request with 502 before it would count as a timeout.
    response.end('{"status":"running","logs":[]}');
  });
  const retries = [];
  const job = await readJobStatus(`${site.url}/api/v1/jobs/a`, { headers: {}, retryDelays: [10, 10, 10], requestMs: 1500, onRetry: message => retries.push(message) });
  assert.equal(job.status, 'running');
  assert.deepEqual(retries, [
    'GarlicSaves job status: HTTP 502, retrying in 0 s (1/3)',
    'GarlicSaves job status: timeout, retrying in 0 s (2/3)',
  ]);
});

test('a status read stops at once on HTTP 403 and after the last retry on 503', async t => {
  const forbidden = await server(t, (_request, response) => { response.writeHead(403); response.end('{"error":"Invalid job token"}'); });
  await assert.rejects(readJobStatus(`${forbidden.url}/x`, { headers: {}, retryDelays: [10] }), /HTTP 403: Invalid job token/);
  assert.equal(forbidden.requests.length, 1);
  const down = await server(t, (_request, response) => { response.writeHead(503); response.end(''); });
  await assert.rejects(readJobStatus(`${down.url}/x`, { headers: {}, retryDelays: [10, 10] }),
    /GarlicSaves stopped answering about this job \(HTTP 503\)\. Nothing was changed/);
  assert.equal(down.requests.length, 3);
});

test('a resign shows the minutes spent waiting and survives a status outage', { timeout: 10000 }, async t => {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'garlic-job-retry-'));
  const temporaryStore = new SaveTemps(path.join(root, 'temporary'));
  t.after(async () => { await temporaryStore.close(); await fs.rm(root, { recursive: true, force: true }); });
  const source = path.join(root, 'sdimg_DATA');
  await fs.writeFile(source, 'original save');
  let polls = 0;
  const site = await server(t, (request, response) => {
    if (request.method === 'POST') { response.end('{"job_id":"j1","job_token":"t1"}'); return; }
    if (request.url.endsWith('/result')) { response.end('resigned bytes'); return; }
    polls++;
    if (polls === 2) { response.writeHead(502); response.end(''); return; }
    response.end(JSON.stringify({ status: polls < 4 ? 'queued' : 'done', queue_position: 2, queue_total: 5, logs: [] }));
  });
  let clock = 0;
  const events = [];
  const result = await runSaveJob({
    operation: 'resign', inputs: [source], output: path.join(root, 'out.zip'), accountId: '0123456789abcdef',
    serverUrl: site.url, workerKey: 'key', temporaryStore, pollIntervalMs: 5, statusRetryDelays: [5],
    now: () => { clock += 70000; return clock; },
    sender: { isDestroyed: () => false, send: (_channel, event) => events.push(event) },
  });
  assert.equal(await fs.readFile(result.output, 'utf8'), 'resigned bytes');
  const statuses = events.filter(event => event.type === 'status').map(event => event.message);
  assert.ok(statuses.includes('resign: queued at position 2 of 5'));
  assert.ok(statuses.some(message => /^resign: queued for \d+ min$/.test(message)), statuses.join(' | '));
  assert.ok(events.some(event => event.type === 'log' && /GarlicSaves job status: HTTP 502, retrying/.test(event.message)));
});
