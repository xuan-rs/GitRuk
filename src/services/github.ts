import { Channel, invoke } from "@tauri-apps/api/core";
import type { Repository, SearchResponse } from "../types/repository";

export function searchRepositories(
  name: string,
  onRepo: (repo: Repository) => void,
): Promise<SearchResponse> {
  const channel = new Channel<Repository>();
  channel.onmessage = onRepo;
  return invoke<SearchResponse>("search_repositories", { name, onRepo: channel });
}
