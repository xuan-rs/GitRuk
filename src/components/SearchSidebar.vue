<script setup lang="ts">
import { ref } from "vue";

const props = defineProps<{
  language: string;
}>();

const emit = defineEmits<{
  "update:language": [value: string];
}>();

type GroupId = "types" | "languages" | "advanced";
type MenuItem = { label: string; value: string };
type Group = {
  id: GroupId;
  title: string;
  items: MenuItem[];
  selectable: boolean;
};

const openGroup = ref<GroupId | null>("types");

const groups: Group[] = [
  {
    id: "types",
    title: "Types",
    items: ["Code", "Repositories", "Issues", "Pull Requests"].map((label) => ({
      label,
      value: label,
    })),
    selectable: false,
  },
  {
    id: "languages",
    title: "Languages",
    items: [
      { label: "All", value: "" },
      { label: "Shell", value: "Shell" },
      { label: "Python", value: "Python" },
      { label: "C++", value: "C++" },
      { label: "Rust", value: "Rust" },
      { label: "JavaScript", value: "JavaScript" },
      { label: "TypeScript", value: "TypeScript" },
      { label: "Go", value: "Go" },
    ],
    selectable: true,
  },
  {
    id: "advanced",
    title: "Advanced",
    items: ["Owner", "Size", "Number of followers"].map((label) => ({ label, value: label })),
    selectable: false,
  },
];

function toggle(id: GroupId) {
  openGroup.value = openGroup.value === id ? null : id;
}

function selectLanguage(value: string) {
  emit("update:language", props.language === value && value !== "" ? "" : value);
}
</script>

<template>
  <div class="sidebar-panel">
    <Transition name="spacer">
      <div v-if="openGroup === null" class="spacer"></div>
    </Transition>
    <template v-for="(group, index) in groups" :key="group.id">
      <div class="group" :class="{ separated: index > 0 }">
        <button
          type="button"
          class="group-header"
          :aria-expanded="openGroup === group.id"
          @click="toggle(group.id)"
        >
          <span class="group-title">{{ group.title }}</span>
          <span class="chevron" :class="{ collapsed: openGroup !== group.id }">▾</span>
        </button>
        <Transition name="expand">
          <div v-if="openGroup === group.id" class="group-list-wrap">
            <ul class="group-list">
              <li v-for="item in group.items" :key="item.label">
                <button
                  v-if="group.selectable"
                  type="button"
                  class="item action"
                  :class="{ active: language === item.value }"
                  @click="selectLanguage(item.value)"
                >
                  {{ item.label }}
                </button>
                <span v-else class="item muted">{{ item.label }}</span>
              </li>
            </ul>
          </div>
        </Transition>
      </div>
      <Transition name="spacer">
        <div v-if="openGroup === group.id" class="spacer"></div>
      </Transition>
    </template>
  </div>
</template>

<style scoped>
.sidebar-panel {
  display: flex;
  flex-direction: column;
  min-height: calc(100vh - 40px);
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

.group-list-wrap {
  display: grid;
  grid-template-rows: 1fr;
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
  overflow: hidden;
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

.muted {
  color: var(--muted);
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
