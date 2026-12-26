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
