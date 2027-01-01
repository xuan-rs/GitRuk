<script setup lang="ts">
import { ref } from "vue";
import SearchBar from "./components/SearchBar.vue";
import SearchSidebar from "./components/SearchSidebar.vue";
import RepositoryList from "./components/RepositoryList.vue";
import RepositoryDetail from "./components/RepositoryDetail.vue";
import UserList from "./components/UserList.vue";
import { useRepositorySearch } from "./composables/useRepositorySearch";
import type { Repository } from "./types/repository";

const {
  query,
  searchMode,
  repositories,
  users,
  availableLanguages,
  selectedLanguage,
  loading,
  error,
  hasSearched,
  search,
  selectLanguage,
  selectMode,
  currentPage,
  hasMore,
  totalPages,
  goToPrev,
  goToNext,
} = useRepositorySearch();

const selectedRepository = ref<Repository | null>(null);

function openRepository(repo: Repository) {
  selectedRepository.value = repo;
  window.scrollTo({ top: 0 });
}

function closeRepository() {
  selectedRepository.value = null;
}
</script>

<template>
  <main class="page" :class="{ detail: selectedRepository, searched: hasSearched && !selectedRepository }">
    <RepositoryDetail
      v-if="selectedRepository"
      :repository="selectedRepository"
      @back="closeRepository"
    />
    <template v-else>
      <div class="search-slot">
        <SearchBar
          v-model="query"
          :loading="loading"
          :placeholder="
            searchMode === 'users' ? 'Search users by login' : 'Search repositories by name'
          "
          @search="search"
        />
      </div>
      <Transition name="sidebar">
        <aside v-if="hasSearched" class="sidebar">
          <SearchSidebar
            :mode="searchMode"
            :language="selectedLanguage"
            :languages="availableLanguages"
            @select="selectLanguage"
            @select-mode="selectMode"
          />
        </aside>
      </Transition>
      <div v-if="hasSearched" class="content">
        <div class="sidebar-spacer" aria-hidden="true"></div>
        <RepositoryList
          v-if="searchMode === 'repositories'"
          :results="repositories"
          :loading="loading"
          :error="error"
          :has-searched="hasSearched"
          :current-page="currentPage"
          :total-pages="totalPages"
          :has-more="hasMore"
          @prev="goToPrev"
          @next="goToNext"
          @select="openRepository"
        />
        <UserList
          v-else
          :results="users"
          :loading="loading"
          :error="error"
          :has-searched="hasSearched"
          :current-page="currentPage"
          :total-pages="totalPages"
          :has-more="hasMore"
          @prev="goToPrev"
          @next="goToNext"
        />
      </div>
    </template>
  </main>
</template>

<style scoped>
.page {
  --sidebar-left: 24px;
  --sidebar-width: 200px;
  --sidebar-gap: 20px;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 0 24px 32px;
  gap: 24px;
}

.search-slot {
  position: fixed;
  top: 50vh;
  left: 0;
  right: 0;
  display: flex;
  justify-content: center;
  padding: 0 24px;
  transform: translateY(-50%);
  background-color: transparent;
  box-shadow: inset 0 -1px 0 transparent;
  transition:
    left 0.25s ease 0s,
    padding 0.25s ease 0s,
    max-width 0.25s ease 0s,
    background-color 0.25s ease 0s,
    box-shadow 0.25s ease 0s,
    top 0.28s ease 0.18s,
    transform 0.28s ease 0.18s;
  z-index: 10;
}

.page.searched .search-slot {
  top: 0;
  left: calc(var(--sidebar-left) + var(--sidebar-width));
  right: 0;
  padding: 0;
  transform: translateY(0);
  background: rgba(246, 253, 251, 0.72);
  box-shadow: inset 0 -1px 0 var(--border);
  backdrop-filter: blur(16px) saturate(120%);
  -webkit-backdrop-filter: blur(16px) saturate(120%);
  transition:
    top 0.28s ease 0s,
    transform 0.28s ease 0s,
    left 0.28s ease 0.22s,
    padding 0.28s ease 0.22s,
    max-width 0.28s ease 0.22s,
    background-color 0.25s ease 0.22s,
    box-shadow 0.25s ease 0.22s;
}

.page.searched .search-slot :deep(.search-wrap) {
  width: 100%;
  max-width: 100%;
  gap: 0;
  transition:
    width 0.28s ease 0.22s,
    max-width 0.28s ease 0.22s,
    gap 0.28s ease 0.22s;
}

.page.searched .search-slot :deep(.search-input) {
  max-width: 100%;
  border: 0 solid transparent;
  border-right: 1px solid var(--border);
  border-radius: 0;
  box-shadow: none;
  padding: 14px 20px;
  background: rgba(255, 255, 255, 0.62);
  transition:
    border-color 0.2s ease,
    box-shadow 0.2s ease,
    border-radius 0.28s ease 0.22s,
    padding 0.28s ease 0.22s,
    max-width 0.28s ease 0.22s,
    background-color 0.25s ease 0.22s;
}

.page.searched .search-slot :deep(.search-input:hover),
.page.searched .search-slot :deep(.search-input:focus) {
  border-right-color: var(--accent);
  box-shadow: inset 0 -2px 0 var(--accent);
  background: rgba(255, 255, 255, 0.82);
}

.page.searched .search-slot :deep(.search-button) {
  border-radius: 0;
  padding: 14px 28px;
  border: 0;
  border-left: 1px solid rgba(126, 232, 213, 0.35);
  background: rgba(126, 232, 213, 0.72);
  transition:
    background 0.15s ease,
    transform 0.15s ease,
    border-radius 0.28s ease 0.22s,
    padding 0.28s ease 0.22s;
}

.content {
  width: min(980px, 100%);
  display: flex;
  flex-direction: row;
  align-items: flex-start;
  gap: var(--sidebar-gap);
}

.page.searched .content {
  margin-top: 80px;
}

.page.detail {
  align-items: stretch;
  justify-content: flex-start;
  padding: 0;
}

.sidebar-spacer {
  width: var(--sidebar-width);
  flex-shrink: 0;
}

.sidebar {
  position: fixed;
  top: 0;
  bottom: 0;
  left: var(--sidebar-left);
  width: var(--sidebar-width);
  padding: 16px 0 24px;
  overflow-y: auto;
  z-index: 20;
}

.sidebar-enter-active,
.sidebar-leave-active {
  transition:
    opacity 0.35s ease,
    transform 0.35s ease;
}

.sidebar-enter-from,
.sidebar-leave-to {
  opacity: 0;
  transform: translateY(-12px);
}
</style>
