import { computed, ref, watch } from "vue";
import { searchRepositories as fetchRepositories } from "../services/github";
import type { Repository } from "../types/repository";

export function useRepositorySearch() {
  const query = ref("");
  const results = ref<Repository[]>([]);
  const selectedLanguage = ref("");
  const loading = ref(false);
  const error = ref("");
  const hasSearched = ref(false);

  const filteredResults = computed(() =>
    selectedLanguage.value
      ? results.value.filter((repo) => repo.language === selectedLanguage.value)
      : results.value,
  );

  async function search() {
    const name = query.value.trim();
    if (!name) {
      results.value = [];
      error.value = "";
      return;
    }

    hasSearched.value = true;
    loading.value = true;
    error.value = "";
    results.value = [];
    selectedLanguage.value = "";

    try {
      const response = await fetchRepositories(name, (repo) => {
        results.value.push(repo);
      });
      error.value = response.error ?? "";
    } catch (err) {
      results.value = [];
      error.value = err instanceof Error ? err.message : String(err);
    } finally {
      loading.value = false;
    }
  }

  watch(query, (value) => {
    if (!value.trim()) {
      results.value = [];
      error.value = "";
      selectedLanguage.value = "";
      hasSearched.value = false;
    }
  });

  return {
    query,
    results: filteredResults,
    selectedLanguage,
    loading,
    error,
    hasSearched,
    search,
  };
}
