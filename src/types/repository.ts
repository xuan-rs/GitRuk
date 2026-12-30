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
  error?: string;
};

export type SearchMode = "repositories" | "users";
