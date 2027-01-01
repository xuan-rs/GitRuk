export type Repository = {
  name: string;
  author: string;
  stars: number;
  language: string;
  updated_at: string;
  image: string;
};

export type SearchResponse = {
  items?: Repository[];
  total_count?: number;
  error?: string;
};

export type User = {
  login: string;
  avatar_url: string;
  html_url: string;
  type: string;
};

export type UserSearchResponse = {
  items?: User[];
  total_count?: number;
  error?: string;
};

export type SearchMode = "repositories" | "users";

export type RepositoryLicense = {
  name: string;
  spdx_id: string;
  key: string;
  url: string;
};

export type RepositoryDetails = {
  license?: RepositoryLicense | null;
  license_text?: string | null;
  readme?: string | null;
  error?: string;
};
