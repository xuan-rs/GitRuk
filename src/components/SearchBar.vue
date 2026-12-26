<script setup lang="ts">
defineProps<{
  modelValue: string;
  loading: boolean;
}>();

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
      placeholder="Search repositories by name"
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
}

.search-input {
  flex: 1;
  min-width: 0;
  max-width: 560px;
  padding: 11px 16px;
  font-size: 14px;
  line-height: 20px;
  color: var(--text);
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 10px;
  outline: none;
  transition:
    border-color 0.2s ease,
    box-shadow 0.2s ease;
}

.search-input::placeholder {
  color: var(--placeholder);
}

.search-input:hover {
  border-color: var(--accent);
}

.search-input:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px rgba(126, 232, 213, 0.3);
}

.search-button {
  padding: 11px 20px;
  font-size: 14px;
  font-weight: 600;
  line-height: 20px;
  color: var(--accent-text);
  background: var(--accent);
  border: none;
  border-radius: 10px;
  cursor: pointer;
  transition:
    background 0.15s ease,
    transform 0.15s ease;
}

.search-button:hover:not(:disabled) {
  background: var(--accent-hover);
  transform: translateY(-1px);
}

.search-button:disabled {
  opacity: 0.6;
  cursor: default;
}
</style>
