// GitHub Pages API deployment with a two-hour deadline. Run by github-script on Windows.
module.exports = async function deployPages({ github, context, core, now = Date.now, sleep = ms => new Promise(resolve => setTimeout(resolve, ms)) }) {
  const deadline = now() + 2 * 60 * 60 * 1000;
  const repo = context.repo;
  const artifacts = await github.paginate(github.rest.actions.listWorkflowRunArtifacts, {
    ...repo, run_id: context.runId, per_page: 100,
  });
  const matches = artifacts.filter(a => a.name === 'github-pages' && !a.expired);
  if (matches.length !== 1) throw new Error('Expected exactly one github-pages artifact for this run');
  let pending;
  let attempts = 0;
  let errors = 0;
  const cancel = async () => {
    if (!pending) return;
    try {
      await github.request('POST /repos/{owner}/{repo}/pages/deployments/{deployment_id}/cancel', {
        ...repo, deployment_id: pending.id,
      });
    } catch { core.warning('Could not cancel the pending Pages deployment'); }
  };
  try {
    while (now() < deadline) {
      if (!pending) {
        attempts++;
        const token = await core.getIDToken();
        core.setSecret(token);
        let response;
        try {
          response = await github.request('POST /repos/{owner}/{repo}/pages/deployments', {
            ...repo, artifact_id: matches[0].id, pages_build_version: context.sha, oidc_token: token,
          });
        } catch (error) {
          throw new Error(`Pages deployment creation failed (HTTP ${error.status || 'unknown'})`);
        }
        pending = response.data;
        if (!pending.id) throw new Error('Pages did not return a deployment ID');
        core.info(`Pages deployment ${pending.id}, attempt ${attempts}/3`);
      }
      let status;
      try {
        const response = await github.request('GET /repos/{owner}/{repo}/pages/deployments/{deployment_id}', {
          ...repo, deployment_id: pending.id,
        });
        status = response.data.status;
        errors = 0;
      } catch (error) {
        const transient = [404, 429, 500, 502, 503, 504].includes(error.status);
        if (!transient || ++errors >= 10) throw new Error(`Pages status request failed (HTTP ${error.status || 'unknown'})`);
        core.warning(`Pages status unavailable (HTTP ${error.status}); retrying`);
      }
      if (status === 'succeed') {
        core.setOutput('page_url', pending.page_url);
        core.info('Pages deployment succeeded');
        pending = null;
        return;
      }
      if (status === 'deployment_failed' && attempts < 3) {
        core.warning('GitHub reported deployment_failed; retrying the same artifact');
        pending = null;
      } else if (['deployment_failed', 'deployment_content_failed', 'deployment_cancelled', 'deployment_lost'].includes(status)) {
        throw new Error(`Pages reported ${status}`);
      } else if (status) {
        core.info(`Pages status: ${status}`);
      }
      await sleep(Math.min(30000, Math.max(0, deadline - now())));
    }
    throw new Error('Pages deployment exceeded the two-hour timeout');
  } catch (error) {
    await cancel();
    throw error;
  }
};
