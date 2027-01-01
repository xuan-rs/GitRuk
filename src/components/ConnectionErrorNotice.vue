<template>
  <div class="connection-error" role="alert">
    <p class="connection-error-message">Request timeout :(</p>
    <p class="connection-error-text">
      GitRuk could not reach api.github.com. Check your network connection and try again.
    </p>
  </div>
</template>

<style scoped>
.connection-error {
  padding: 16px 18px;
  background: var(--tint-soft);
  border: 1px solid var(--border);
  border-left: 3px solid var(--accent);
  border-radius: 12px;
  box-shadow: 0 2px 8px var(--shadow-soft);
}

.connection-error-message {
  margin: 0 0 6px;
  font-size: 14px;
  font-weight: 700;
  color: var(--accent-text);
}

.connection-error-text {
  margin: 0;
  font-size: 13px;
  line-height: 1.6;
  color: var(--muted);
}
</style>
