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
  assignment: CityCampaignAssignment
  completedLevelsByCity: Record<string, number[]>
  achievements: string[]
}

export const CITY_CAMPAIGN_PROGRESS_ID = 'city-campaign-v1'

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
  const hash = [...input].reduce((value, character) => Math.imul(value ^ character.charCodeAt(0), 16777619) >>> 0, 2166136261)
  return String(hash || 1)
}

export function isValidCityCampaignProgress(cities: CityStorySummary[], progress: CityCampaignProgress): boolean {
  const ids = cities.map((city) => city.id)
  if (!Number.isInteger(progress.assignment?.seed) || progress.assignment.cityOrder.length !== 50 || new Set(progress.assignment.cityOrder).size !== 50 ||
      progress.assignment.cityOrder.some((id) => !ids.includes(id)) || Object.keys(progress.assignment.levelOrderByCity).length !== 50) return false
  const citiesValid = ids.every((id) => {
    const levels = progress.assignment.levelOrderByCity[id]
    const completed = progress.completedLevelsByCity[id]
    return Array.isArray(levels) && levels.length === 50 && new Set(levels).size === 50 &&
      levels.every((level) => Number.isInteger(level) && level >= 1 && level <= 50) &&
      Array.isArray(completed) && new Set(completed).size === completed.length && completed.every((level) => levels.includes(level))
  })
  return citiesValid && Array.isArray(progress.achievements) && progress.achievements.every((achievement) => {
    const cityId = achievement.replace(/^city-/, '')
    return ids.includes(cityId) && (progress.completedLevelsByCity[cityId]?.length ?? 0) === 50
  })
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
    assignment: createCityCampaignAssignment(cities, seed),
    completedLevelsByCity: Object.fromEntries(cities.map((city) => [city.id, []])),
    achievements: [],
  }
}

export function completeCityLevel(progress: CityCampaignProgress, cityId: string, level: number): CityCampaignProgress {
  if (!progress.assignment.cityOrder.includes(cityId) || !Number.isInteger(level) || level < 1 || level > 50) return progress
  const completed = [...new Set([...(progress.completedLevelsByCity[cityId] ?? []), level])].sort((a, b) => a - b)
  const completedLevelsByCity = { ...progress.completedLevelsByCity, [cityId]: completed }
  const achievements = completed.length === 50
    ? [...new Set([...progress.achievements, `city-${cityId}`])]
    : progress.achievements
  return { ...progress, completedLevelsByCity, achievements }
}
