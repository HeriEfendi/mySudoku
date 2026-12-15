import { describe, expect, it } from 'vitest'
import { CITY_STORIES, validateCityStories } from './cityStories'
import {
  cityLevelDifficulty,
  cityLevelSeed,
  completeCityLevel,
  createCityCampaignAssignment,
  createEmptyCityCampaign,
  isCityUnlockedAt,
  isValidCityCampaignProgress,
} from './cityCampaign'

const cities = Array.from({ length: 50 }, (_, index) => ({ id: `city-${index}`, name: `Kota ${index}`, landmark: `Landmark ${index}`, continent: 'Asia' }))

describe('city campaign assignment', () => {
  it('validates the curated 50-city roster and all landmark artwork keys', () => {
    expect(CITY_STORIES).toHaveLength(50)
    expect(validateCityStories(CITY_STORIES)).toBe(true)
    expect(new Set(CITY_STORIES.map((city) => city.continent)).size).toBe(5)
  })

  it('keeps a per-install city and level permutation deterministic and complete', () => {
    const first = createCityCampaignAssignment(cities, 321)
    expect(createCityCampaignAssignment(cities, 321)).toEqual(first)
    expect(first.cityOrder).toHaveLength(50)
    expect(new Set(first.cityOrder)).toEqual(new Set(cities.map((city) => city.id)))
    expect(isValidCityCampaignProgress(cities, createEmptyCityCampaign(cities, 321))).toBe(true)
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

  it('records city achievements exactly when all 50 levels are complete in any order', () => {
    let progress = createEmptyCityCampaign(cities, 8)
    progress = completeCityLevel(progress, 'city-0', 25)
    progress = completeCityLevel(progress, 'city-0', 5)
    expect(progress.completedLevelsByCity['city-0']).toEqual([5, 25])
    expect(isValidCityCampaignProgress(cities, progress)).toBe(true)

    for (let level = 1; level <= 50; level++) {
      if (level === 50) continue
      progress = completeCityLevel(progress, 'city-0', level)
    }
    expect(progress.achievements).toEqual([])
    progress = completeCityLevel(progress, 'city-0', 50)
    expect(progress.achievements).toEqual(['city-city-0'])
    expect(isValidCityCampaignProgress(cities, progress)).toBe(true)
    expect(isValidCityCampaignProgress(cities, { ...progress, achievements: [] })).toBe(false)
    expect(completeCityLevel(progress, 'unknown', 1)).toBe(progress)
  })

  it('unlocks the next city at 20 completed levels while keeping trophy at 50', () => {
    let progress = createEmptyCityCampaign(cities, 15)
    const firstCity = progress.assignment.cityOrder[0]!
    expect(isCityUnlockedAt(progress, 0)).toBe(true)
    expect(isCityUnlockedAt(progress, 1)).toBe(false)

    for (let level = 1; level <= 19; level++) {
      progress = completeCityLevel(progress, firstCity, level)
    }
    expect(isCityUnlockedAt(progress, 1)).toBe(false)
    expect(progress.achievements).toEqual([])

    progress = completeCityLevel(progress, firstCity, 20)
    expect(isCityUnlockedAt(progress, 1)).toBe(true)
    expect(progress.achievements).toEqual([])
  })

  it('assigns stable seeded puzzle recipes on a gradual six-tier difficulty curve', () => {
    expect(cityLevelSeed(321, 'jakarta', 1)).toBe(cityLevelSeed(321, 'jakarta', 1))
    expect(cityLevelSeed(321, 'jakarta', 1)).not.toBe(cityLevelSeed(322, 'jakarta', 1))
    expect([1, 9, 17, 25, 33, 42].map(cityLevelDifficulty)).toEqual(['easy', 'medium', 'hard', 'expert', 'master', 'extreme'])
  })

  it('derives 2,500 distinct deterministic offline puzzle seeds for one campaign assignment', () => {
    const assignment = createCityCampaignAssignment(cities, 888)
    const seeds = assignment.cityOrder.flatMap((cityId) => assignment.levelOrderByCity[cityId]!.map((puzzleId) => cityLevelSeed(assignment.seed, cityId, puzzleId)))
    expect(seeds).toHaveLength(2500)
    expect(new Set(seeds).size).toBe(2500)
  })
})
