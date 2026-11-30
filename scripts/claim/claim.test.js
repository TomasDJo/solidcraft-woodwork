'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { decide, lapsed, run } = require('./claim.js');

const base = { body: '/claim', issueOpen: true, assignees: [], user: 'ann', canWrite: false, number: 7 };
const NOW = Date.parse('2026-11-30T12:00:00Z');
const ago = (h) => new Date(NOW - h * 3600 * 1000).toISOString();
const labeled = (h) => ({ event: 'labeled', label: { name: 'in progress' }, created_at: ago(h) });
const xref = (state, full_name = 'o/r') => ({
  event: 'cross-referenced',
  source: { issue: { number: 9, state, pull_request: {}, repository: { full_name } } },
});
const sweep = (o) => lapsed({ timeline: [], openPulls: [], repo: 'o/r', number: 7, updatedAt: ago(1), now: NOW, ...o });

test('/claim on a free open issue claims it', () => {
  const d = decide(base);
  assert.equal(d.act, 'claim');
  assert.match(d.reply, /^Claimed by @ann\. .*`Part of #7` or `Closes #7` within 72 h/);
  assert.equal(decide({ ...base, body: '  /claim\n' }).act, 'claim');
});

test('only the exact commands count', () => {
  for (const body of ['/claim please', 'I will /claim', '/claimed', '', null]) assert.deepEqual(decide({ ...base, body }), { act: null });
});

test('/claim on a held or closed issue changes nothing', () => {
  const held = decide({ ...base, assignees: ['bob'] });
  assert.equal(held.act, null);
  assert.match(held.reply, /@bob has this one/);
  assert.equal(decide({ ...base, assignees: ['ann'] }).act, null);
  const closed = decide({ ...base, issueOpen: false });
  assert.equal(closed.act, null);
  assert.match(closed.reply, /closed/);
});

test('/unclaim by the assignee or a maintainer only', () => {
  const un = { ...base, body: '/unclaim', assignees: ['ann'] };
  assert.deepEqual(decide(un), { act: 'unclaim', reply: 'Released.' });
  assert.equal(decide({ ...un, user: 'bob' }).act, null);
  assert.equal(decide({ ...un, user: 'bob', canWrite: true }).act, 'unclaim');
  assert.equal(decide({ ...un, assignees: [] }).act, null);
});

test('the sweep releases a claim older than 72 h without an open PR', () => {
  assert.equal(sweep({ timeline: [labeled(71)] }), false);
  assert.equal(sweep({ timeline: [labeled(73)] }), true);
  assert.equal(sweep({ timeline: [labeled(200), labeled(10)] }), false); // the last labelling counts
  assert.equal(sweep({ updatedAt: ago(100) }), true); // no labelled event: the update time
});

test('an open PR holds the claim, a closed or foreign one does not', () => {
  const old = [labeled(100)];
  assert.equal(sweep({ timeline: [...old, xref('open')] }), false);
  assert.equal(sweep({ timeline: [...old, xref('closed')] }), true);
  assert.equal(sweep({ timeline: [...old, xref('open', 'x/fork')] }), true);
  assert.equal(sweep({ timeline: old, openPulls: [{ body: 'Part of #7' }] }), false);
  assert.equal(sweep({ timeline: old, openPulls: [{ body: 'Closes #70' }] }), true);
});

// A fake github-script client that records the writes.
function fake({ issues = [], timeline = [], pulls = [], permission = 'read' } = {}) {
  const calls = [];
  const rec = (name) => async (a) => (calls.push([name, a]), { data: {} });
  const list = (data) => async () => ({ data });
  return {
    calls,
    github: {
      paginate: async (fn, a) => (await fn(a)).data,
      rest: {
        repos: { getCollaboratorPermissionLevel: async () => ({ data: { permission } }) },
        pulls: { list: list(pulls) },
        issues: {
          createLabel: async () => { throw Object.assign(new Error('exists'), { status: 422 }); },
          addAssignees: rec('assign'), addLabels: rec('label'), removeAssignees: rec('unassign'),
          removeLabel: rec('unlabel'), createComment: rec('comment'),
          listForRepo: list(issues), listEventsForTimeline: list(timeline),
        },
      },
    },
  };
}
const event = (body, issue = {}) => ({
  eventName: 'issue_comment',
  repo: { owner: 'o', repo: 'r' },
  payload: { issue: { number: 7, state: 'open', assignees: [], ...issue }, comment: { body, user: { login: 'ann', type: 'User' } } },
});

test('run: a claim assigns, labels (label already there) and replies', async () => {
  const { github, calls } = fake();
  await run({ github, context: event('/claim') });
  assert.deepEqual(calls.map((c) => c[0]), ['assign', 'label', 'comment']);
  assert.deepEqual(calls[0][1].assignees, ['ann']);
});

test('run: comments on pull requests and other text are ignored', async () => {
  const { github, calls } = fake();
  await run({ github, context: event('/claim', { pull_request: {} }) });
  await run({ github, context: event('thanks') });
  assert.equal(calls.length, 0);
});

test('run: a maintainer releases someone else\'s claim', async () => {
  const { github, calls } = fake({ permission: 'write' });
  await run({ github, context: event('/unclaim', { assignees: [{ login: 'bob' }] }) });
  assert.deepEqual(calls.map((c) => c[0]), ['unassign', 'unlabel', 'comment']);
});

test('run: the sweep releases only the lapsed issue', async () => {
  const issues = [{ number: 7, updated_at: ago(100), assignees: [{ login: 'bob' }] }];
  const { github, calls } = fake({ issues, timeline: [labeled(100)] });
  const released = await run({ github, context: { eventName: 'schedule', repo: { owner: 'o', repo: 'r' } }, now: NOW });
  assert.deepEqual(released, [7]);
  assert.match(calls.at(-1)[1].body, /lapsed/);
  const held = fake({ issues, timeline: [labeled(100)], pulls: [{ body: 'Closes #7' }] });
  assert.deepEqual(await run({ github: held.github, context: { eventName: 'schedule', repo: { owner: 'o', repo: 'r' } }, now: NOW }), []);
});
