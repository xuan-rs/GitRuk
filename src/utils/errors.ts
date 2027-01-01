export function isRateLimitError(message: string): boolean {
  return /rate limit|too many requests|abuse detection/i.test(message);
}

export function isRequestFailedError(message: string): boolean {
  return /request failed|error sending request|failed to connect|network error/i.test(message);
}
