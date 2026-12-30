import { Channel, invoke } from "@tauri-apps/api/core";
import type { Repository, SearchResponse, UserSearchResponse } from "../types/repository";

export function searchRepositories(
  name: string,
  language: string,
  onRepo: (repo: Repository) => void,
): Promise<SearchResponse> {
  const channel = new Channel<Repository>();
  channel.onmessage = onRepo;
  return invoke<SearchResponse>("search_repositories", { name, language, onRepo: channel });
}

export function searchUsers(name: string): Promise<UserSearchResponse> {
  return invoke<UserSearchResponse>("search_users", { name });
}
