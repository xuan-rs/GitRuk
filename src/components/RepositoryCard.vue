<script setup lang="ts">
import { ref, watch } from "vue";
import type { Repository } from "../types/repository";
import { formatDate } from "../utils/date";

const props = defineProps<{
  repo: Repository;
}>();

const emit = defineEmits<{
  select: [];
}>();

const imageFailed = ref(false);

watch(
  () => props.repo.image,
  () => {
    imageFailed.value = false;
  },
);
</script>

<template>
  <li
    class="repo-card"
    role="button"
    tabindex="0"
    @click="emit('select')"
    @keydown.enter.prevent="emit('select')"
    @keydown.space.prevent="emit('select')"
  >
    <div class="repo-image">
      <img
        v-if="repo.image && !imageFailed"
        :src="repo.image"
        :alt="`${repo.name} image`"
        loading="lazy"
        @error="imageFailed = true"
      />
      <span v-else class="image-fallback">{{ (repo.name || "?").charAt(0).toUpperCase() }}</span>
    </div>

    <div class="repo-body">
      <div class="repo-top">
        <div class="repo-title">{{ repo.name || "Untitled" }}</div>
        <span class="stars" title="Stars">★ {{ repo.stars }}</span>
      </div>
      <div class="repo-author">by {{ repo.author || "Unknown" }}</div>
      <div class="repo-meta">
        <span class="language">{{ repo.language || "Unknown" }}</span>
        <span class="updated">Updated {{ formatDate(repo.updated_at) }}</span>
      </div>
    </div>
  </li>
</template>

<style scoped>
.repo-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 16px 18px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-left: 3px solid var(--accent);
  border-radius: 12px;
  box-shadow: 0 2px 8px var(--shadow-soft);
  cursor: pointer;
  transition:
    border-color 0.15s ease,
    box-shadow 0.15s ease,
    transform 0.15s ease;
}

.repo-card:hover,
.repo-card:focus-visible {
  border-color: var(--accent);
  box-shadow: 0 6px 16px var(--shadow-hover);
  transform: translateY(-1px);
}

.repo-card:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.repo-image {
  width: 52px;
  height: 52px;
  flex-shrink: 0;
  border-radius: 12px;
  overflow: hidden;
  background: linear-gradient(135deg, #a7f3e6, var(--accent));
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid rgba(42, 140, 128, 0.1);
}

.repo-image img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.image-fallback {
  font-size: 22px;
  font-weight: 700;
  color: var(--accent-text);
}

.repo-body {
  flex: 1;
  min-width: 0;
}

.repo-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.repo-title {
  font-size: 16px;
  font-weight: 700;
  color: var(--text);
  word-break: break-word;
}

.stars {
  flex-shrink: 0;
  padding: 3px 10px;
  font-size: 13px;
  font-weight: 600;
  color: var(--accent-strong);
  background: var(--tint);
  border-radius: 999px;
  white-space: nowrap;
}

.repo-author {
  margin-top: 2px;
  font-size: 13px;
  color: var(--muted);
}

.repo-meta {
  margin-top: 10px;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
  font-size: 12px;
  color: var(--muted);
}

.language {
  padding: 2px 9px;
  color: var(--accent-strong);
  background: var(--tint-soft);
  border-radius: 999px;
}

.updated {
  color: #94b5b0;
}
</style>
