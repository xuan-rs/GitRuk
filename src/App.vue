<script setup lang="ts">
import SearchBar from "./components/SearchBar.vue";
import SearchSidebar from "./components/SearchSidebar.vue";
import RepositoryList from "./components/RepositoryList.vue";
import { useRepositorySearch } from "./composables/useRepositorySearch";

const { query, results, selectedLanguage, loading, error, hasSearched, search } =
  useRepositorySearch();
</script>

<template>
  <main class="page" :class="{ searched: hasSearched }">
    <div class="search-slot">
      <SearchBar v-model="query" :loading="loading" @search="search" />
    </div>
    <Transition name="sidebar">
      <aside v-if="hasSearched" class="sidebar">
        <SearchSidebar v-model:language="selectedLanguage" />
      </aside>
    </Transition>
    <div v-if="hasSearched" class="content">
      <div class="sidebar-spacer" aria-hidden="true"></div>
      <RepositoryList
        :results="results"
        :loading="loading"
        :error="error"
        :has-searched="hasSearched"
      />
    </div>
  </main>
</template>

<style scoped>
.page {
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
  left: 50%;
  width: min(660px, 100%);
  display: flex;
  justify-content: center;
  padding: 0;
  transform: translate(-50%, -50%);
  transition:
    top 0.35s ease,
    transform 0.35s ease,
    padding 0.35s ease,
    background-color 0.35s ease;
  z-index: 10;
}

.page.searched .search-slot {
  top: 0;
  padding: 24px 0;
  transform: translate(-50%, 0);
  background: var(--bg);
}

.content {
  width: min(980px, 100%);
  display: flex;
  flex-direction: row;
  align-items: flex-start;
  gap: 20px;
}

.page.searched .content {
  margin-top: 116px;
}

.sidebar-spacer {
  width: 200px;
  flex-shrink: 0;
}

.sidebar {
  position: fixed;
  top: 0;
  bottom: 0;
  left: 24px;
  width: 200px;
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
