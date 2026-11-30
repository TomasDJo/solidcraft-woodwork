// The /claim bot (.github/workflows/claim.yml, through actions/github-script). The decisions are
// pure functions (tested in claim.test.js); run() does the GitHub calls. The comment text is only
// compared with the two commands, never run.
'use strict';

const LABEL = 'in progress';
const HOURS = 72;
const HOUR = 3600 * 1000;

// What a comment asks for: { act, reply }. act is 'claim', 'unclaim' or null (reply only, or nothing).
function decide({ body, issueOpen, assignees, user, canWrite, number }) {
  const cmd = String(body || '').trim();
  if (cmd !== '/claim' && cmd !== '/unclaim') return { act: null };
  if (!issueOpen) return { act: null, reply: 'This issue is closed, so it cannot be claimed.' };
  const others = assignees.filter((a) => a !== user);
  if (cmd === '/claim') {
    if (others.length) return { act: null, reply: `${others.map((a) => '@' + a).join(', ')} has this one already.` };
    if (assignees.includes(user)) return { act: null, reply: `@${user}, you have this one already.` };
    return {
      act: 'claim',
      reply: `Claimed by @${user}. Please open a draft PR with \`Part of #${number}\` or \`Closes #${number}\` within ${HOURS} h; the claim lapses otherwise. \`/unclaim\` releases it.`,
    };
  }
  if (!assignees.length) return { act: null, reply: 'Nobody has claimed this one.' };
  if (!assignees.includes(user) && !canWrite) return { act: null, reply: `Only the assignee or a maintainer can release this, @${user}.` };
  return { act: 'unclaim', reply: 'Released.' };
}

// Whether a pull request's text points at issue n (`#n` not followed by a digit).
const mentions = (text, n) => new RegExp(`#${n}(?![0-9])`).test(String(text || ''));

// The daily sweep's decision for one labelled issue: release it when the label is older than
// 72 h and no open pull request of this repo references it (cross-reference or body link).
function lapsed({ timeline, openPulls, repo, number, updatedAt, now }) {
  let since = null;
  for (const ev of timeline) if (ev.event === 'labeled' && ev.label?.name === LABEL) since = ev.created_at;
  if (now - Date.parse(since || updatedAt) < HOURS * HOUR) return false;
  const crossRef = timeline.some((ev) => {
    const src = ev.event === 'cross-referenced' && ev.source?.issue;
    return src && src.pull_request && src.state === 'open' && src.repository?.full_name?.toLowerCase() === repo.toLowerCase();
  });
  return !crossRef && !openPulls.some((p) => mentions(p.body, number));
}

async function run({ github, context, now = Date.now() }) {
  const r = context.repo;
  const repo = `${r.owner}/${r.repo}`;
  const comment = (issue_number, body) => github.rest.issues.createComment({ ...r, issue_number, body });
  const release = async (issue) => {
    const assignees = (issue.assignees || []).map((a) => a.login);
    if (assignees.length) await github.rest.issues.removeAssignees({ ...r, issue_number: issue.number, assignees });
    await github.rest.issues.removeLabel({ ...r, issue_number: issue.number, name: LABEL }).catch((e) => {
      if (e.status !== 404) throw e;
    });
  };

  if (context.eventName === 'issue_comment') {
    const { issue, comment: c } = context.payload;
    if (issue.pull_request || c.user.type === 'Bot') return;
    const user = c.user.login;
    let canWrite = false;
    if (String(c.body).trim() === '/unclaim') {
      const { data } = await github.rest.repos.getCollaboratorPermissionLevel({ ...r, username: user });
      canWrite = ['admin', 'maintain', 'write'].includes(data.role_name || data.permission);
    }
    const d = decide({
      body: c.body,
      issueOpen: issue.state === 'open',
      assignees: (issue.assignees || []).map((a) => a.login),
      user,
      canWrite,
      number: issue.number,
    });
    if (d.act === 'claim') {
      await github.rest.issues.createLabel({ ...r, name: LABEL, color: 'fbca04', description: 'Someone is working on this' }).catch((e) => {
        if (e.status !== 422) throw e; // exists
      });
      await github.rest.issues.addAssignees({ ...r, issue_number: issue.number, assignees: [user] });
      await github.rest.issues.addLabels({ ...r, issue_number: issue.number, labels: [LABEL] });
    } else if (d.act === 'unclaim') {
      await release(issue);
    }
    if (d.reply) await comment(issue.number, d.reply);
    return d;
  }

  // schedule or workflow_dispatch: the sweep.
  const issues = await github.paginate(github.rest.issues.listForRepo, { ...r, state: 'open', labels: LABEL, per_page: 100 });
  const openPulls = await github.paginate(github.rest.pulls.list, { ...r, state: 'open', per_page: 100 });
  const released = [];
  for (const issue of issues) {
    if (issue.pull_request) continue;
    const timeline = await github.paginate(github.rest.issues.listEventsForTimeline, { ...r, issue_number: issue.number, per_page: 100 });
    if (!lapsed({ timeline, openPulls, repo, number: issue.number, updatedAt: issue.updated_at, now })) continue;
    await release(issue);
    await comment(issue.number, `The claim lapsed: no pull request referenced this issue within ${HOURS} h. Anyone can \`/claim\` it now.`);
    released.push(issue.number);
  }
  return released;
}

module.exports = { LABEL, decide, lapsed, mentions, run };
