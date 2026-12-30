<script setup lang="ts">
import { ref, watch } from "vue";
import type { User } from "../types/repository";

const props = defineProps<{
  user: User;
}>();

const imageFailed = ref(false);

watch(
  () => props.user.avatar_url,
  () => {
    imageFailed.value = false;
  },
);
</script>

<template>
  <li class="user-card">
    <div class="user-avatar">
      <img
        v-if="user.avatar_url && !imageFailed"
        :src="user.avatar_url"
        :alt="`${user.login} avatar`"
        loading="lazy"
        @error="imageFailed = true"
      />
      <span v-else class="image-fallback">{{ (user.login || "?").charAt(0).toUpperCase() }}</span>
    </div>

    <div class="user-body">
      <div class="user-top">
        <div class="user-login">{{ user.login || "Unknown" }}</div>
        <span class="user-type">{{ user.type || "User" }}</span>
      </div>
    </div>
  </li>
</template>

<style scoped>
.user-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 16px 18px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-left: 3px solid var(--accent);
  border-radius: 12px;
  box-shadow: 0 2px 8px var(--shadow-soft);
  transition:
    border-color 0.15s ease,
    box-shadow 0.15s ease,
    transform 0.15s ease;
}

.user-card:hover {
  border-color: var(--accent);
  box-shadow: 0 6px 16px var(--shadow-hover);
  transform: translateY(-1px);
}

.user-avatar {
  width: 52px;
  height: 52px;
  flex-shrink: 0;
  border-radius: 50%;
  overflow: hidden;
  background: linear-gradient(135deg, #a7f3e6, var(--accent));
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid rgba(42, 140, 128, 0.1);
}

.user-avatar img {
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

.user-body {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
}

.user-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
}

.user-login {
  font-size: 16px;
  font-weight: 700;
  color: var(--text);
  word-break: break-word;
}

.user-type {
  flex-shrink: 0;
  padding: 3px 10px;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: var(--accent-strong);
  background: var(--tint);
  border-radius: 999px;
  white-space: nowrap;
}

</style>
