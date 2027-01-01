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
  currentPage: number;
  totalPages: number;
  hasMore: boolean;
  onPrev: () => void;
  onNext: () => void;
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
    <div class="pagination-controls">
      <button
        type="button"
        class="pagination-button"
        :disabled="currentPage <= 1"
        @click="onPrev"
      >
        ←
      </button>
      <span class="pagination-number">{{ currentPage }}</span>
      <button
        type="button"
        class="pagination-button"
        :disabled="!hasMore"
        @click="onNext"
      >
        →
      </button>
    </div>
    <p class="pagination-total">Total: {{ totalPages }} pages</p>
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

.next-button {
  margin-top: 12px;
  padding: 7px 14px;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--accent-strong);
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 999px;
  cursor: pointer;
  transition:
    background 0.15s ease,
    border-color 0.15s ease;
}

.next-button:hover {
  background: var(--tint);
  border-color: var(--accent);
}

.pagination-controls {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  margin-top: 12px;
}

.pagination-button {
  min-width: 28px;
  padding: 6px 10px;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--muted);
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 7px;
  cursor: pointer;
  transition:
    background 0.15s ease,
    color 0.15s ease,
    border-color 0.15s ease;
}

.pagination-button:disabled {
  opacity: 0.45;
  cursor: default;
}

.pagination-button:not(:disabled):hover {
  color: var(--accent-strong);
  background: var(--tint);
  border-color: var(--accent);
}

.pagination-number {
  font-size: 13px;
  font-weight: 700;
  color: var(--text);
}

.pagination-total {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--muted);
  text-align: center;
}
</style>
