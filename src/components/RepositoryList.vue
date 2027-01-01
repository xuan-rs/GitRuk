<script setup lang="ts">
import type { Repository } from "../types/repository";
import RepositoryCard from "./RepositoryCard.vue";
import RateLimitNotice from "./RateLimitNotice.vue";
import ConnectionErrorNotice from "./ConnectionErrorNotice.vue";
import { isRateLimitError, isRequestFailedError } from "../utils/errors";

defineProps<{
  results: Repository[];
  loading: boolean;
  error: string;
  hasSearched: boolean;
}>();

const emit = defineEmits<{
  select: [repo: Repository];
}>();
</script>

<template>
  <section v-if="hasSearched" class="results" aria-live="polite">
    <p v-if="loading && !results.length" class="status">Searching...</p>
    <template v-else>
      <div v-if="error && isRateLimitError(error)" class="notice-wrap">
        <RateLimitNotice />
      </div>
      <div v-else-if="error && isRequestFailedError(error)" class="notice-wrap">
        <ConnectionErrorNotice />
      </div>
      <p v-else-if="error" class="status error">{{ error }}</p>
      <p v-if="results.length" class="status count">{{ results.length }} repositories</p>
      <p v-else-if="!error" class="status">No repositories found.</p>
    </template>

    <ul v-if="results.length" class="repo-list">
      <RepositoryCard
        v-for="repo in results"
        :key="`${repo.author}/${repo.name}`"
        :repo="repo"
        @select="emit('select', repo)"
      />
    </ul>
  </section>
</template>

<style scoped>
.results {
  flex: 1;
  width: 100%;
  min-width: 0;
}

.status {
  margin: 0;
  padding: 16px 4px;
  font-size: 14px;
  color: var(--muted);
  text-align: center;
}

.status.error {
  color: var(--error);
}

.notice-wrap {
  padding: 8px 0 4px;
}

.status.count {
  padding: 8px 4px 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--accent-strong);
  text-align: left;
}

.repo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
</style>
