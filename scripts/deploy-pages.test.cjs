const { test } = require('node:test');
const assert = require('node:assert/strict');
const deploy = require('./deploy-pages.cjs');

function harness(status) {
  let clock = 0, creates = 0, cancels = 0;
  const outputs = {};
  const args = {
    context: { repo: { owner: 'test', repo: 'site' }, runId: 1, sha: 'test-sha' },
    core: { info() {}, warning() {}, setSecret() {}, async getIDToken() { return 'test-only'; }, setOutput(k, v) { outputs[k] = v; } },
    now: () => clock,
    sleep: async ms => { clock += ms; },
    github: {
      rest: { actions: { listWorkflowRunArtifacts() {} } },
      async paginate() { return [{ id: 10, name: 'github-pages', expired: false }]; },
      async request(route, payload) {
        if (route.endsWith('/cancel')) { cancels++; return {}; }
        if (route.startsWith('POST')) { creates++; assert.equal(payload.artifact_id, 10); return { data: { id: String(creates), page_url: 'https://test.github.io/site/' } }; }
        return { data: { status: status(clock, creates) } };
      },
    },
  };
  return { args, outputs, state: () => ({ clock, creates, cancels }) };
}

test('waits past the action ten-minute cap and succeeds after 43 minutes', async () => {
  const h = harness(ms => ms >= 43 * 60000 ? 'succeed' : 'syncing_files');
  await deploy(h.args);
  assert.equal(h.state().clock, 43 * 60000);
  assert.equal(h.outputs.page_url, 'https://test.github.io/site/');
  assert.equal(h.state().cancels, 0);
});

test('cancels a deployment at the two-hour deadline', async () => {
  const h = harness(() => 'syncing_files');
  await assert.rejects(deploy(h.args), /two-hour timeout/);
  assert.equal(h.state().clock, 7200000);
  assert.equal(h.state().cancels, 1);
});

test('retries GitHub deployment failures at most three times', async () => {
  const h = harness(() => 'deployment_failed');
  await assert.rejects(deploy(h.args), /deployment_failed/);
  assert.equal(h.state().creates, 3);
});

test('does not retry invalid deployment content', async () => {
  const h = harness(() => 'deployment_content_failed');
  await assert.rejects(deploy(h.args), /deployment_content_failed/);
  assert.equal(h.state().creates, 1);
});
