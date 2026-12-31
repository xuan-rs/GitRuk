<template>
  <div class="rate-limit-notice" role="status">
    <p class="rate-limit-title">GitHub rate limit reached</p>
    <p class="rate-limit-text">
      This network has hit GitHub's unauthenticated API limit. Wait a few minutes and try again,
      or set the <code>GITHUB_TOKEN</code> environment variable to a personal access token for a
      higher limit, then restart GitRuk.
    </p>
  </div>
</template>

<style scoped>
.rate-limit-notice {
  padding: 16px 18px;
  background: var(--tint-soft);
  border: 1px solid var(--border);
  border-left: 3px solid var(--accent);
  border-radius: 12px;
  box-shadow: 0 2px 8px var(--shadow-soft);
}

.rate-limit-title {
  margin: 0 0 6px;
  font-size: 14px;
  font-weight: 700;
  color: var(--accent-text);
}

.rate-limit-text {
  margin: 0;
  font-size: 13px;
  line-height: 1.6;
  color: var(--muted);
}

.rate-limit-text code {
  padding: 1px 5px;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px;
  color: var(--accent-strong);
  background: var(--tint);
  border-radius: 4px;
}
</style>
