<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Repository, RepositoryDetails } from "../types/repository";
import { getRepositoryDetails } from "../services/github";
import { prepareReadmeHtml } from "../utils/readme";
import { isRateLimitError, isRequestFailedError } from "../utils/errors";
import RateLimitNotice from "./RateLimitNotice.vue";
import ConnectionErrorNotice from "./ConnectionErrorNotice.vue";

type DetailView = "readme" | "license";

const props = defineProps<{
  repository: Repository;
}>();

const emit = defineEmits<{
  back: [];
}>();

const details = ref<RepositoryDetails | null>(null);
const loading = ref(true);
const error = ref("");
const activeView = ref<DetailView>("readme");
let requestId = 0;

const license = computed(() => details.value?.license ?? null);
const licenseText = computed(() => details.value?.license_text ?? "");
const readmeHtml = computed(() => {
  const readme = details.value?.readme;
  if (!readme) return "";
  return prepareReadmeHtml(readme, props.repository.author, props.repository.name);
});

async function load() {
  const id = ++requestId;
  loading.value = true;
  error.value = "";
  activeView.value = "readme";
  details.value = null;

  try {
    const response = await getRepositoryDetails(props.repository.author, props.repository.name);
    if (id !== requestId) return;
    if (response.error) {
      error.value = response.error;
      return;
    }
    details.value = response;
  } catch (err) {
    if (id !== requestId) return;
    error.value = err instanceof Error ? err.message : String(err);
  } finally {
    if (id === requestId) loading.value = false;
  }
}

watch(() => [props.repository.author, props.repository.name], load, { immediate: true });

function handleReadmeClick(event: MouseEvent) {
  const target = event.target as HTMLElement | null;
  const anchor = target?.closest("a[href]");
  if (!anchor) return;

  event.preventDefault();
  const href = anchor.getAttribute("href");
  if (href) {
    void openUrl(href).catch(() => undefined);
  }
}
</script>

<template>
  <div class="detail">
    <aside class="detail-menu" aria-label="Repository sections">
      <button type="button" class="back-button" @click="emit('back')">← Back</button>
      <div class="menu-divider" aria-hidden="true"></div>
      <button
        type="button"
        class="menu-item"
        :class="{ active: activeView === 'readme' }"
        :aria-current="activeView === 'readme' ? 'page' : undefined"
        @click="activeView = 'readme'"
      >
        README
      </button>
      <button
        type="button"
        class="menu-item"
        :class="{ active: activeView === 'license' }"
        :aria-current="activeView === 'license' ? 'page' : undefined"
        @click="activeView = 'license'"
      >
        LICENSE
      </button>
    </aside>

    <div class="detail-main">
      <header class="detail-header">
        <div class="detail-title">
          <span class="detail-author">{{ repository.author }}</span>
          <span class="detail-slash">/</span>
          <span class="detail-name">{{ repository.name }}</span>
        </div>
      </header>

      <p v-if="loading" class="status">Loading repository...</p>
      <div v-else-if="error && isRateLimitError(error)" class="detail-notice">
        <RateLimitNotice />
      </div>
      <div v-else-if="error && isRequestFailedError(error)" class="detail-notice">
        <ConnectionErrorNotice />
      </div>
      <p v-else-if="error" class="status error">{{ error }}</p>

      <div v-else-if="details" class="detail-body">
        <div class="detail-content">
          <template v-if="activeView === 'readme'">
            <div
              v-if="readmeHtml"
              class="readme-body"
              v-html="readmeHtml"
              @click="handleReadmeClick"
            ></div>
            <p v-else class="muted">No README.md found.</p>
          </template>

          <template v-else>
            <p v-if="!license" class="muted">No license</p>
            <template v-else>
              <div class="license-summary">
                <span class="license-name">{{ license.name || "Unknown license" }}</span>
                <span v-if="license.spdx_id" class="license-id">{{ license.spdx_id }}</span>
              </div>
              <p v-if="!licenseText" class="muted license-muted">License text is unavailable.</p>
              <pre v-else class="license-text">{{ licenseText }}</pre>
            </template>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.detail {
  width: 100%;
  padding: 24px 0 48px;
}

.detail-main {
  margin-left: 304px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.detail-header {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 16px;
  min-height: 36px;
  margin-left: -80px;
  padding: 0 24px 14px 80px;
  border-bottom: 1px solid var(--border);
}

.back-button {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  padding: 8px 12px;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--accent-strong);
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 7px;
  cursor: pointer;
  transition:
    background 0.15s ease,
    border-color 0.15s ease;
}

.back-button:hover {
  background: var(--tint);
  border-color: var(--accent);
}

.menu-divider {
  height: 1px;
  margin: 6px 0;
  background: var(--border);
}

.detail-title {
  display: flex;
  align-items: baseline;
  gap: 6px;
  min-width: 0;
  font-size: 20px;
  font-weight: 700;
}

.detail-author {
  color: var(--muted);
  font-weight: 600;
}

.detail-slash {
  color: var(--placeholder);
}

.detail-name {
  color: var(--text);
  word-break: break-word;
}

.status {
  max-width: 760px;
  margin: 0;
  padding: 32px 4px;
  font-size: 14px;
  color: var(--muted);
  text-align: center;
}

.status.error {
  color: var(--error);
}

.detail-notice {
  max-width: 760px;
  margin-top: 18px;
}

.detail-body {
  display: block;
}

.detail-menu {
  position: fixed;
  top: 24px;
  bottom: 24px;
  left: 24px;
  width: 200px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 4px 16px 4px 0;
  border-right: 1px solid var(--border);
  overflow-y: auto;
  z-index: 5;
}

.menu-item {
  width: 100%;
  padding: 8px 10px;
  font: inherit;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-align: left;
  text-transform: uppercase;
  color: var(--text);
  background: transparent;
  border: none;
  border-radius: 7px;
  cursor: pointer;
  transition:
    background 0.15s ease,
    color 0.15s ease;
}

.menu-item:hover {
  background: var(--tint-soft);
}

.menu-item.active {
  color: var(--accent-strong);
  background: var(--tint);
  font-weight: 700;
}

.detail-content {
  width: 100%;
  max-width: 760px;
  min-width: 0;
  margin-top: 18px;
  padding-bottom: 48px;
}

.muted {
  margin: 0;
  font-size: 13px;
  color: var(--muted);
}

.license-muted {
  margin-top: 10px;
}

.license-summary {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
}

.license-name {
  font-size: 18px;
  font-weight: 700;
  color: var(--text);
}

.license-id {
  padding: 3px 9px;
  font-size: 12px;
  font-weight: 600;
  color: var(--accent-strong);
  background: var(--tint);
  border-radius: 999px;
}

.license-text {
  margin: 0;
  font-size: 13px;
  line-height: 1.6;
  color: var(--text);
  white-space: pre-wrap;
}

.readme-body {
  font-size: 14px;
  line-height: 1.7;
  color: var(--text);
  overflow-wrap: break-word;
}

.readme-body :deep(> :first-child) {
  margin-top: 0;
}

.readme-body :deep(> :last-child) {
  margin-bottom: 0;
}

.readme-body :deep(h1),
.readme-body :deep(h2),
.readme-body :deep(h3),
.readme-body :deep(h4),
.readme-body :deep(h5),
.readme-body :deep(h6) {
  margin: 1.4em 0 0.6em;
  font-weight: 700;
  line-height: 1.3;
  color: var(--text);
}

.readme-body :deep(h1) {
  padding-bottom: 0.3em;
  font-size: 1.7em;
  border-bottom: 1px solid var(--border);
}

.readme-body :deep(h2) {
  padding-bottom: 0.25em;
  font-size: 1.35em;
  border-bottom: 1px solid var(--border);
}

.readme-body :deep(h3) {
  font-size: 1.15em;
}

.readme-body :deep(p) {
  margin: 0 0 1em;
}

.readme-body :deep(a) {
  color: var(--accent-strong);
  text-decoration: none;
}

.readme-body :deep(a:hover) {
  text-decoration: underline;
}

.readme-body :deep(img) {
  max-width: 100%;
  height: auto;
}

.readme-body :deep(code) {
  padding: 0.15em 0.35em;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.9em;
  background: var(--tint);
  border-radius: 5px;
}

.readme-body :deep(pre) {
  margin: 0 0 1em;
  padding: 14px;
  overflow-x: auto;
  background: var(--tint-soft);
  border: 1px solid var(--border);
  border-radius: 10px;
}

.readme-body :deep(pre code) {
  padding: 0;
  font-size: 0.85em;
  background: transparent;
}

.readme-body :deep(blockquote) {
  margin: 0 0 1em;
  padding: 0 1em;
  color: var(--muted);
  border-left: 3px solid var(--border);
}

.readme-body :deep(ul),
.readme-body :deep(ol) {
  margin: 0 0 1em;
  padding-left: 1.5em;
}

.readme-body :deep(li) {
  margin: 0.3em 0;
}

.readme-body :deep(table) {
  display: block;
  width: max-content;
  max-width: 100%;
  margin-bottom: 1em;
  overflow-x: auto;
  border-collapse: collapse;
}

.readme-body :deep(th),
.readme-body :deep(td) {
  padding: 6px 12px;
  border: 1px solid var(--border);
}

.readme-body :deep(th) {
  background: var(--tint-soft);
}

.readme-body :deep(hr) {
  margin: 1.5em 0;
  border: none;
  border-top: 1px solid var(--border);
}
</style>
