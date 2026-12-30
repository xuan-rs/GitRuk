import { ref, watch } from "vue";
import {
  searchRepositories as fetchRepositories,
  searchUsers as fetchUsers,
} from "../services/github";
import type { Repository, SearchMode, User } from "../types/repository";

function collectLanguages(repositories: Repository[]): string[] {
  const counts = new Map<string, number>();
  for (const repo of repositories) {
    const language = repo.language.trim();
    if (!language) continue;
    counts.set(language, (counts.get(language) ?? 0) + 1);
  }
  return [...counts.entries()]
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .map(([language]) => language);
}

export function useRepositorySearch() {
  const query = ref("");
  const searchMode = ref<SearchMode>("repositories");
  const repositories = ref<Repository[]>([]);
  const users = ref<User[]>([]);
  const availableLanguages = ref<string[]>([]);
  const selectedLanguage = ref("");
  const loading = ref(false);
  const error = ref("");
  const hasSearched = ref(false);
  let requestId = 0;

  function clearResults() {
    repositories.value = [];
    users.value = [];
    availableLanguages.value = [];
    selectedLanguage.value = "";
    error.value = "";
  }

  async function runRepositorySearch(
    name: string,
    language: string,
    updateLanguages: boolean,
    id: number,
  ) {
    loading.value = true;
    error.value = "";
    repositories.value = [];

    try {
      const response = await fetchRepositories(name, language, (repo) => {
        if (id === requestId) repositories.value.push(repo);
      });
      if (id !== requestId) return;
      error.value = response.error ?? "";
      if (updateLanguages) {
        availableLanguages.value = collectLanguages(repositories.value);
      }
    } catch (err) {
      if (id !== requestId) return;
      repositories.value = [];
      error.value = err instanceof Error ? err.message : String(err);
      if (updateLanguages) {
        availableLanguages.value = [];
      }
    } finally {
      if (id === requestId) loading.value = false;
    }
  }

  async function runUserSearch(name: string, id: number) {
    loading.value = true;
    error.value = "";
    users.value = [];

    try {
      const response = await fetchUsers(name);
      if (id !== requestId) return;
      users.value = response.items ?? [];
      error.value = response.error ?? "";
    } catch (err) {
      if (id !== requestId) return;
      users.value = [];
      error.value = err instanceof Error ? err.message : String(err);
    } finally {
      if (id === requestId) loading.value = false;
    }
  }

  async function search() {
    const name = query.value.trim();
    if (!name) {
      clearResults();
      return;
    }

    const id = ++requestId;
    hasSearched.value = true;
    clearResults();
    if (searchMode.value === "users") {
      await runUserSearch(name, id);
    } else {
      await runRepositorySearch(name, "", true, id);
    }
  }

  async function selectLanguage(value: string) {
    const name = query.value.trim();
    if (!name) return;
    const next = selectedLanguage.value === value && value !== "" ? "" : value;
    selectedLanguage.value = next;
    if (searchMode.value !== "repositories") return;
    const id = ++requestId;
    error.value = "";
    repositories.value = [];
    await runRepositorySearch(name, next, false, id);
  }

  function selectMode(mode: SearchMode) {
    if (searchMode.value === mode) return;
    searchMode.value = mode;
    if (query.value.trim()) {
      void search();
    } else {
      requestId++;
      clearResults();
      loading.value = false;
    }
  }

  watch(query, (value) => {
    if (!value.trim()) {
      requestId++;
      clearResults();
      hasSearched.value = false;
      loading.value = false;
    }
  });

  return {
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
  };
}
