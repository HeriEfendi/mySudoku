import { describe, expect, it } from 'vitest'
import { createCityCampaignAssignment } from './cityCampaign'

const cities = Array.from({ length: 50 }, (_, index) => ({ id: `city-${index}`, name: `Kota ${index}`, landmark: `Landmark ${index}`, continent: 'Asia' }))

describe('city campaign assignment', () => {
  it('keeps a per-install city and level permutation deterministic and complete', () => {
    const first = createCityCampaignAssignment(cities, 321)
    expect(createCityCampaignAssignment(cities, 321)).toEqual(first)
    expect(first.cityOrder).toHaveLength(50)
    expect(new Set(first.cityOrder)).toEqual(new Set(cities.map((city) => city.id)))
    for (const id of first.cityOrder) {
      const levels = first.levelOrderByCity[id]!
      expect(levels).toHaveLength(50)
      expect(new Set(levels)).toEqual(new Set(Array.from({ length: 50 }, (_, index) => index + 1)))
    }
  })

  it('creates different orderings from different seeds and rejects invalid rosters', () => {
    expect(createCityCampaignAssignment(cities, 321).cityOrder).not.toEqual(createCityCampaignAssignment(cities, 123).cityOrder)
    expect(() => createCityCampaignAssignment(cities.slice(1), 1)).toThrow('tepat 50 kota')
  })
})
