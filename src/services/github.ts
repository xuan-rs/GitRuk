import { Channel, invoke } from "@tauri-apps/api/core";
import type {
  Repository,
  RepositoryDetails,
  SearchResponse,
  UserSearchResponse,
} from "../types/repository";

export function searchRepositories(
  name: string,
  language: string,
  onRepo: (repo: Repository) => void,
  page: number = 1,
): Promise<SearchResponse> {
  const channel = new Channel<Repository>();
  channel.onmessage = onRepo;
  return invoke<SearchResponse>("search_repositories", {
    name,
    language,
    page,
    onRepo: channel,
  });
}

export function searchUsers(name: string, page: number = 1): Promise<UserSearchResponse> {
  return invoke<UserSearchResponse>("search_users", { name, page });
}

export function getRepositoryDetails(owner: string, repo: string): Promise<RepositoryDetails> {
  return invoke<RepositoryDetails>("get_repository_details", { owner, repo });
}
