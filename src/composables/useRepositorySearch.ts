import { ref, watch } from "vue";
import { searchRepositories as fetchRepositories } from "../services/github";
import type { Repository } from "../types/repository";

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
  const results = ref<Repository[]>([]);
  const availableLanguages = ref<string[]>([]);
  const selectedLanguage = ref("");
  const loading = ref(false);
  const error = ref("");
  const hasSearched = ref(false);

  async function runSearch(name: string, language: string, updateLanguages: boolean) {
    hasSearched.value = true;
    loading.value = true;
    error.value = "";
    results.value = [];

    try {
      const response = await fetchRepositories(name, language, (repo) => {
        results.value.push(repo);
      });
      error.value = response.error ?? "";
      if (updateLanguages) {
        availableLanguages.value = collectLanguages(results.value);
      }
    } catch (err) {
      results.value = [];
      error.value = err instanceof Error ? err.message : String(err);
      if (updateLanguages) {
        availableLanguages.value = [];
      }
    } finally {
      loading.value = false;
    }
  }

  async function search() {
    const name = query.value.trim();
    if (!name) {
      results.value = [];
      error.value = "";
      availableLanguages.value = [];
      selectedLanguage.value = "";
      return;
    }

    selectedLanguage.value = "";
    await runSearch(name, "", true);
  }

  async function selectLanguage(value: string) {
    const name = query.value.trim();
    if (!name) return;
    const next = selectedLanguage.value === value && value !== "" ? "" : value;
    selectedLanguage.value = next;
    await runSearch(name, next, false);
  }

  watch(query, (value) => {
    if (!value.trim()) {
      results.value = [];
      error.value = "";
      selectedLanguage.value = "";
      availableLanguages.value = [];
      hasSearched.value = false;
    }
  });

  return {
    query,
    results,
    availableLanguages,
    selectedLanguage,
    loading,
    error,
    hasSearched,
    search,
    selectLanguage,
  };
}
