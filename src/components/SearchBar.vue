<script setup lang="ts">
withDefaults(
  defineProps<{
    modelValue: string;
    loading: boolean;
    placeholder?: string;
  }>(),
  { placeholder: "Search repositories by name" },
);

const emit = defineEmits<{
  "update:modelValue": [value: string];
  search: [];
}>();
</script>

<template>
  <div class="search-wrap">
    <input
      :value="modelValue"
      class="search-input"
      type="text"
      :placeholder="placeholder"
      aria-label="Search repositories"
      spellcheck="false"
      @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      @keydown.enter.prevent="emit('search')"
    />
    <button class="search-button" type="button" :disabled="loading" @click="emit('search')">
      Search
    </button>
  </div>
</template>

<style scoped>
.search-wrap {
  width: min(720px, 100%);
  display: flex;
  justify-content: center;
  gap: 8px;
  transition:
    width 0.25s ease 0s,
    max-width 0.25s ease 0s,
    gap 0.25s ease 0s;
}

.search-input {
  flex: 1;
  min-width: 0;
  max-width: 560px;
  padding: 11px 16px;
  font-size: 14px;
  line-height: 20px;
  color: var(--text);
  background: rgba(255, 255, 255, 0.62);
  border: 1px solid rgba(217, 245, 238, 0.9);
  border-radius: 10px;
  outline: none;
  backdrop-filter: blur(14px) saturate(120%);
  -webkit-backdrop-filter: blur(14px) saturate(120%);
  transition:
    border-color 0.2s ease,
    box-shadow 0.2s ease,
    border-radius 0.25s ease 0s,
    padding 0.25s ease 0s,
    max-width 0.25s ease 0s,
    background-color 0.25s ease 0s;
}

.search-input::placeholder {
  color: var(--placeholder);
}

.search-input:hover {
  border-color: #bfeee4;
  background: rgba(255, 255, 255, 0.78);
}

.search-input:focus {
  border-color: var(--accent);
  box-shadow: 0 6px 18px rgba(42, 140, 128, 0.1);
  background: rgba(255, 255, 255, 0.84);
}

.search-button {
  padding: 11px 20px;
  font-size: 14px;
  font-weight: 600;
  line-height: 20px;
  color: var(--accent-text);
  background: rgba(126, 232, 213, 0.72);
  border: 1px solid rgba(126, 232, 213, 0.45);
  border-radius: 10px;
  cursor: pointer;
  backdrop-filter: blur(14px) saturate(120%);
  -webkit-backdrop-filter: blur(14px) saturate(120%);
  transition:
    background 0.15s ease,
    transform 0.15s ease,
    border-radius 0.25s ease 0s,
    padding 0.25s ease 0s;
}

.search-button:hover:not(:disabled) {
  background: rgba(94, 234, 212, 0.82);
  transform: translateY(-1px);
}

.search-button:disabled {
  opacity: 0.6;
  cursor: default;
}
</style>
