export function isRateLimitError(message: string): boolean {
  return /rate limit|too many requests|abuse detection/i.test(message);
}
