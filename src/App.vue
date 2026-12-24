<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { ref, watch } from "vue";

type Repository = {
  name: string;
  author: string;
  stars: number;
  language: string;
  updated_at: string;
};

type SearchResponse = {
  items?: Repository[];
  error?: string;
};

const query = ref("");
const results = ref<Repository[]>([]);
const loading = ref(false);
const error = ref("");
const hasSearched = ref(false);

async function searchRepositories() {
  const name = query.value.trim();
  if (!name) {
    results.value = [];
    error.value = "";
    return;
  }

  hasSearched.value = true;
  loading.value = true;
  error.value = "";

  try {
    const response = await invoke<SearchResponse>("search_repositories", { name });
    results.value = response.items ?? [];
    error.value = response.error ?? "";
  } catch (err) {
    results.value = [];
    error.value = err instanceof Error ? err.message : String(err);
  } finally {
    loading.value = false;
  }
}

watch(query, (value) => {
  if (!value.trim()) {
    results.value = [];
    error.value = "";
    hasSearched.value = false;
  }
});

function formatDate(value: string) {
  if (!value) return "Unknown";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleDateString();
}
</script>

<template>
  <main class="page" :class="{ searched: hasSearched }">
    <div class="search-wrap">
      <input
        v-model="query"
        class="search-input"
        type="text"
        placeholder="Search repositories by name"
        aria-label="Search repositories"
        spellcheck="false"
        @keydown.enter.prevent="searchRepositories"
      />
      <button class="search-button" type="button" :disabled="loading" @click="searchRepositories">
        Search
      </button>
    </div>

    <section v-if="hasSearched" class="results" aria-live="polite">
      <p v-if="loading" class="status">Searching...</p>
      <template v-else>
        <p v-if="error" class="status error">{{ error }}</p>
        <p v-if="results.length" class="status count">{{ results.length }} repositories</p>
        <p v-else-if="!error" class="status">No repositories found.</p>
      </template>

      <ul v-if="results.length" class="repo-list">
        <li v-for="repo in results" :key="`${repo.author}/${repo.name}`" class="repo-card">
          <div class="repo-header">
            <div class="repo-name">
              <span class="author">{{ repo.author || "Unknown" }}</span>
              <span class="separator">/</span>
              <span class="name">{{ repo.name || "Untitled" }}</span>
            </div>
            <div class="stars" title="Stars">★ {{ repo.stars }}</div>
          </div>
          <div class="repo-meta">
            <span>{{ repo.language || "Unknown" }}</span>
            <span class="dot">•</span>
            <span>Updated {{ formatDate(repo.updated_at) }}</span>
          </div>
        </li>
      </ul>
    </section>
  </main>
</template>

<style>
*,
*::before,
*::after {
  box-sizing: border-box;
}

html,
body,
#app {
  margin: 0;
  min-height: 100%;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue",
    Arial, sans-serif;
  color: #1f2328;
  background: #f6f8fa;
}
</style>

<style scoped>
.page {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 0 24px 24px;
  gap: 24px;
}

.search-wrap {
  width: min(720px, 100%);
  display: flex;
  justify-content: center;
  gap: 8px;
  margin-top: 50vh;
  transform: translateY(-50%);
  transition:
    margin-top 0.35s ease,
    transform 0.35s ease;
}

.page.searched .search-wrap {
  margin-top: 32px;
  transform: translateY(0);
}

.search-input {
  flex: 1;
  min-width: 0;
  max-width: 560px;
  padding: 10px 14px;
  font-size: 14px;
  line-height: 20px;
  color: #1f2328;
  background: #ffffff;
  border: 1px solid #d0d7de;
  border-radius: 6px;
  outline: none;
  transition:
    width 0.2s ease,
    border-color 0.2s ease,
    box-shadow 0.2s ease;
}

.search-input::placeholder {
  color: #8c959f;
}

.search-input:hover {
  border-color: #afb8c1;
}

.search-input:focus {
  border-color: #0969da;
  box-shadow: 0 0 0 3px rgba(9, 105, 218, 0.15);
}

.search-button {
  padding: 10px 16px;
  font-size: 14px;
  line-height: 20px;
  color: #ffffff;
  background: #1f883d;
  border: 1px solid rgba(31, 35, 40, 0.15);
  border-radius: 6px;
  cursor: pointer;
  transition: background 0.15s ease;
}

.search-button:hover:not(:disabled) {
  background: #1a7f37;
}

.search-button:disabled {
  opacity: 0.6;
  cursor: default;
}

.results {
  width: min(720px, 100%);
}

.status {
  margin: 0;
  padding: 16px 4px;
  font-size: 14px;
  color: #656d76;
  text-align: center;
}

.status.error {
  color: #cf222e;
}

.status.count {
  padding: 8px 4px 0;
  font-size: 13px;
}

.repo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.repo-card {
  background: #ffffff;
  border: 1px solid #d8dee4;
  border-radius: 8px;
  padding: 14px 16px;
}

.repo-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.repo-name {
  display: flex;
  align-items: baseline;
  gap: 4px;
  min-width: 0;
  font-size: 15px;
  line-height: 1.4;
  word-break: break-word;
}

.author {
  color: #656d76;
}

.separator {
  color: #8c959f;
}

.name {
  font-weight: 600;
  color: #0969da;
}

.stars {
  flex-shrink: 0;
  font-size: 13px;
  color: #656d76;
  white-space: nowrap;
}

.repo-meta {
  margin-top: 8px;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: #656d76;
}

.dot {
  color: #8c959f;
}
</style>
