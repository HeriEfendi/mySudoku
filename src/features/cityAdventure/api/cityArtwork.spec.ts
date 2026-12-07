import { describe, expect, it } from 'vitest'
import { validateCityIllustrations } from './cityArtwork'
import { CITY_STORIES } from './cityStories'
import { cityIllustrationUrl } from './cityArtwork'

describe('offline city artwork package', () => {
  it('loads supplied WebP files and reports missing city art so the UI can show a placeholder', () => {
    const ids = CITY_STORIES.map((city) => city.id)
    expect(validateCityIllustrations(ids)).toBe(false)
    expect(validateCityIllustrations(ids.slice(1))).toBe(false)
    expect(validateCityIllustrations([])).toBe(false)
    expect(cityIllustrationUrl('jakarta')).toBeTruthy()
    expect(cityIllustrationUrl('unknown-city')).toBeNull()
  })
})
