import { CITY_STORIES_PACKAGE_VERSION } from './cityStories'

export interface CityStorySummary {
  id: string
  name: string
  landmark: string
  continent: string
}

export interface CityCampaignAssignment {
  seed: number
  cityOrder: string[]
  levelOrderByCity: Record<string, number[]>
}

export interface CityCampaignProgress {
  campaignVersion: number
  assignment: CityCampaignAssignment
  completedLevelsByCity: Record<string, number[]>
  achievements: string[]
}

export const CITY_CAMPAIGN_PROGRESS_ID = 'city-campaign-v1'
export const CITY_CAMPAIGN_VERSION = CITY_STORIES_PACKAGE_VERSION
export const CITY_UNLOCK_THRESHOLD = 20
export const CITY_TROPHY_THRESHOLD = 50

export function isCityUnlockedAt(progress: CityCampaignProgress, index: number): boolean {
  if (index <= 0) return true
  const prevCityId = progress.assignment.cityOrder[index - 1]
  if (!prevCityId) return false
  return (progress.completedLevelsByCity[prevCityId]?.length ?? 0) >= CITY_UNLOCK_THRESHOLD
}

export function cityLevelDifficulty(level: number): 'easy' | 'medium' | 'hard' | 'expert' | 'master' | 'extreme' {
  if (level <= 8) return 'easy'
  if (level <= 16) return 'medium'
  if (level <= 24) return 'hard'
  if (level <= 32) return 'expert'
  if (level <= 41) return 'master'
  return 'extreme'
}

export function cityLevelSeed(seed: number, cityId: string, puzzleId: number): string {
  const input = `${seed}|${cityId}|${puzzleId}`
  let hash = 0xcbf29ce484222325n
  for (const byte of new TextEncoder().encode(input)) {
    hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n)
  }
  return String(hash || 1n)
}

export function isValidCityCampaignProgress(cities: CityStorySummary[], progress: CityCampaignProgress): boolean {
  const ids = cities.map((city) => city.id)
  if (!progress || !progress.assignment || !progress.completedLevelsByCity || !Array.isArray(progress.achievements) ||
      progress.campaignVersion !== CITY_CAMPAIGN_VERSION ||
      !Array.isArray(progress.assignment.cityOrder) || !progress.assignment.levelOrderByCity || !Number.isInteger(progress.assignment.seed) ||
      progress.assignment.cityOrder.length !== 50 || new Set(progress.assignment.cityOrder).size !== 50 ||
      progress.assignment.cityOrder.some((id) => !ids.includes(id)) || Object.keys(progress.assignment.levelOrderByCity).length !== 50) return false
  const citiesValid = ids.every((id) => {
    const levels = progress.assignment.levelOrderByCity[id]
    const completed = progress.completedLevelsByCity[id]
    return Array.isArray(levels) && levels.length === 50 && new Set(levels).size === 50 &&
      levels.every((level) => Number.isInteger(level) && level >= 1 && level <= 50) &&
      Array.isArray(completed) && new Set(completed).size === completed.length && completed.every((level) => Number.isInteger(level) && level >= 1 && level <= 50 && levels.includes(level))
  })
  if (!citiesValid || new Set(progress.achievements).size !== progress.achievements.length) return false
  const expectedAchievements = ids.filter((id) => progress.completedLevelsByCity[id]?.length === 50).map((id) => `city-${id}`)
  return expectedAchievements.length === progress.achievements.length && expectedAchievements.every((id) => progress.achievements.includes(id))
}

function nextRandom(state: { value: number }): number {
  let value = state.value >>> 0
  value ^= value << 13
  value ^= value >>> 17
  value ^= value << 5
  state.value = value >>> 0 || 0x6d2b79f5
  return state.value
}

function shuffled(values: number[], state: { value: number }): number[] {
  const result = [...values]
  for (let index = result.length - 1; index > 0; index--) {
    const swapIndex = nextRandom(state) % (index + 1)
    ;[result[index], result[swapIndex]] = [result[swapIndex]!, result[index]!]
  }
  return result
}

export function createCityCampaignAssignment(cities: CityStorySummary[], seed: number): CityCampaignAssignment {
  if (cities.length !== 50) throw new Error('Petualangan Kota membutuhkan tepat 50 kota.')
  const ids = cities.map((city) => city.id)
  if (new Set(ids).size !== ids.length || ids.some((id) => !id)) throw new Error('ID kota harus unik dan tidak kosong.')
  const storedSeed = seed >>> 0 || 0x6d2b79f5
  const state = { value: storedSeed }
  const cityIndexes = shuffled(ids.map((_, index) => index), state)
  const levelOrderByCity = Object.fromEntries(ids.map((id) => [id, shuffled(Array.from({ length: 50 }, (_, index) => index + 1), state)]))
  return { seed: storedSeed, cityOrder: cityIndexes.map((index) => ids[index]!), levelOrderByCity }
}

export function createInstallationSeed(randomValues: Uint32Array): number {
  const seed = randomValues[0] ?? 0
  return seed >>> 0 || 0x6d2b79f5
}

export function createEmptyCityCampaign(cities: CityStorySummary[], seed: number): CityCampaignProgress {
  return {
    campaignVersion: CITY_CAMPAIGN_VERSION,
    assignment: createCityCampaignAssignment(cities, seed),
    completedLevelsByCity: Object.fromEntries(cities.map((city) => [city.id, []])),
    achievements: [],
  }
}

export function completeCityLevel(progress: CityCampaignProgress, cityId: string, level: number): CityCampaignProgress {
  if (!progress.assignment.cityOrder.includes(cityId) || !Number.isInteger(level) || level < 1 || level > 50) return progress
  const existing = progress.completedLevelsByCity[cityId] ?? []
  if (existing.includes(level)) return progress
  const completed = [...existing, level].sort((a, b) => a - b)
  const completedLevelsByCity = { ...progress.completedLevelsByCity, [cityId]: completed }
  const achievements = completed.length === 50
    ? [...new Set([...progress.achievements, `city-${cityId}`])]
    : progress.achievements
  return { ...progress, completedLevelsByCity, achievements }
}
