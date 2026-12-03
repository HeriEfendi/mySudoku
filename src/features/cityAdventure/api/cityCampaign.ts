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
  const state = { value: seed >>> 0 || 0x6d2b79f5 }
  const cityIndexes = shuffled(ids.map((_, index) => index), state)
  const levelOrderByCity = Object.fromEntries(ids.map((id) => [id, shuffled(Array.from({ length: 50 }, (_, index) => index + 1), state)]))
  return { seed: state.value, cityOrder: cityIndexes.map((index) => ids[index]!), levelOrderByCity }
}

export function createInstallationSeed(randomValues: Uint32Array): number {
  const seed = randomValues[0] ?? 0
  return seed >>> 0 || 0x6d2b79f5
}
