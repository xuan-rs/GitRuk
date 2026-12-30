<script setup lang="ts">
import { computed, ref } from "vue";
import type { SearchMode } from "../types/repository";

const props = defineProps<{
  mode: SearchMode;
  language: string;
  languages: string[];
}>();

const emit = defineEmits<{
  select: [value: string];
  selectMode: [value: SearchMode];
}>();

type GroupId = "advanced" | "languages";
type MenuItem = { label: string; value: string };
type Group = {
  id: GroupId;
  title: string;
  items: MenuItem[];
};

const openGroups = ref<Record<GroupId, boolean>>({
  languages: true,
  advanced: false,
});

const groups = computed<Group[]>(() => [
  {
    id: "languages",
    title: "Languages",
    items: [
      { label: "All", value: "" },
      ...props.languages.map((language) => ({ label: language, value: language })),
    ],
  },
  {
    id: "advanced",
    title: "Advanced",
    items: [
      { label: "Repositories", value: "repositories" },
      { label: "Users", value: "users" },
    ],
  },
]);

const hasOpenGroup = computed(() => Object.values(openGroups.value).some(Boolean));

function isOpen(id: GroupId) {
  return openGroups.value[id];
}

function toggle(id: GroupId) {
  openGroups.value[id] = !openGroups.value[id];
}

function isActive(id: GroupId, value: string) {
  return id === "advanced" ? props.mode === value : props.language === value;
}

function selectItem(id: GroupId, value: string) {
  if (id === "advanced") {
    emit("selectMode", value as SearchMode);
    return;
  }
  emit("select", value);
}
</script>

<template>
  <div class="sidebar-panel">
    <Transition name="spacer">
      <div v-if="!hasOpenGroup" class="spacer"></div>
    </Transition>
    <template v-for="(group, index) in groups" :key="group.id">
      <div class="group" :class="[group.id, { open: isOpen(group.id), separated: index > 0 }]">
        <button
          type="button"
          class="group-header"
          :aria-expanded="isOpen(group.id)"
          @click="toggle(group.id)"
        >
          <span class="group-title">{{ group.title }}</span>
          <span class="chevron" :class="{ collapsed: !isOpen(group.id) }">▾</span>
        </button>
        <Transition name="expand">
          <div v-if="isOpen(group.id)" class="group-list-wrap">
            <ul class="group-list">
              <li v-for="item in group.items" :key="item.label">
                <button
                  type="button"
                  class="item action"
                  :class="{ active: isActive(group.id, item.value) }"
                  @click="selectItem(group.id, item.value)"
                >
                  {{ item.label }}
                </button>
              </li>
            </ul>
          </div>
        </Transition>
      </div>
    </template>
  </div>
</template>

<style scoped>
.sidebar-panel {
  display: flex;
  flex-direction: column;
  height: calc(100vh - 40px);
  padding: 2px 16px 2px 0;
  background: transparent;
  border-right: 1px solid var(--border);
}

.spacer {
  flex: 1 1 0;
  min-height: 0;
  transition: flex-grow 0.22s ease;
}

.spacer-enter-from,
.spacer-leave-to {
  flex-grow: 0;
}

.group {
  display: flex;
  flex-direction: column;
  flex: 0 0 auto;
  min-height: 0;
  transition:
    flex-grow 0.22s ease,
    flex-basis 0.22s ease;
}

.group.open {
  flex: 1 1 0;
}

.group:not(.open) .group-list-wrap {
  flex: 0 0 auto;
}

.group-list-wrap {
  display: grid;
  grid-template-rows: 1fr;
  flex: 1 1 0;
  min-height: 0;
  opacity: 1;
  transition:
    grid-template-rows 0.22s ease,
    opacity 0.22s ease;
}

.expand-enter-from,
.expand-leave-to {
  grid-template-rows: 0fr;
  opacity: 0;
}

.group-list-wrap > .group-list {
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.group.separated {
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid var(--border);
}

.group-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  padding: 4px 10px;
  font: inherit;
  background: transparent;
  border: none;
  cursor: pointer;
  border-radius: 7px;
}

.group-header:hover {
  background: var(--tint-soft);
}

.group-title {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--muted);
}

.chevron {
  font-size: 10px;
  color: var(--muted);
  transition: transform 0.15s ease;
}

.chevron.collapsed {
  transform: rotate(-90deg);
}

.group-list {
  list-style: none;
  margin: 6px 0 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.item {
  display: block;
  width: 100%;
  padding: 6px 10px;
  font: inherit;
  font-size: 13px;
  line-height: 18px;
  text-align: left;
  border: none;
  border-radius: 7px;
  background: transparent;
}

.advanced .item {
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}

.action {
  color: var(--text);
  cursor: pointer;
  transition: background 0.15s ease, color 0.15s ease;
}

.action:hover {
  background: var(--tint-soft);
}

.action.active {
  color: var(--accent-strong);
  background: var(--tint);
  font-weight: 600;
}
</style>
