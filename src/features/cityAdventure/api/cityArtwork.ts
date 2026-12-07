const illustrationAssets = import.meta.glob('../assets/cities/*.webp', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>

export function cityIllustrationUrl(cityId: string): string | null {
  return illustrationAssets[`../assets/cities/${cityId}.webp`] ?? null
}

export function validateCityIllustrations(cityIds: string[]): boolean {
  const urls = cityIds.map(cityIllustrationUrl)
  return cityIds.length === 50 && urls.every((url): url is string => typeof url === 'string' && url.length > 0)
}
