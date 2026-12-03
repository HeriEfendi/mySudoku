<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { loadContentProgress, saveContentProgress } from '../../collections/api/contentProgress'
import CityIllustration from '../ui/CityIllustration.vue'
import { CITY_STORIES, validateCityStories } from '../api/cityStories'
import {
  CITY_CAMPAIGN_PROGRESS_ID,
  cityLevelDifficulty,
  cityLevelSeed,
  createEmptyCityCampaign,
  createInstallationSeed,
  isValidCityCampaignProgress,
  type CityCampaignProgress,
} from '../api/cityCampaign'

const router = useRouter()
const progress = ref<CityCampaignProgress | null>(null)
const selectedCityId = ref('')
const error = ref('')
const loading = ref(false)
const citiesById = new Map(CITY_STORIES.map((city) => [city.id, city]))
const orderedCities = computed(() => (progress.value?.assignment.cityOrder ?? []).flatMap((id) => {
  const city = citiesById.get(id)
  return city ? [city] : []
}))
const selectedCity = computed(() => citiesById.get(selectedCityId.value) ?? orderedCities.value[0])
const selectedCityProgress = computed(() => progress.value?.completedLevelsByCity[selectedCityId.value] ?? [])
const completedCitySet = computed(() => new Set(progress.value?.achievements.map((id) => id.replace(/^city-/, '')) ?? []))
const isCityUnlocked = (index: number) => index === 0 || completedCitySet.value.has(orderedCities.value[index - 1]?.id ?? '')

async function persist(next: CityCampaignProgress) {
  await saveContentProgress(CITY_CAMPAIGN_PROGRESS_ID, next)
  progress.value = next
}

async function initialize() {
  if (!validateCityStories(CITY_STORIES)) {
    error.value = 'Paket Petualangan Kota tidak valid.'
    return
  }
  if (!isTauri()) return
  loading.value = true
  try {
    const stored = await loadContentProgress<CityCampaignProgress | null>(CITY_CAMPAIGN_PROGRESS_ID, null)
    let campaign = stored
    if (!campaign) {
      campaign = createEmptyCityCampaign(CITY_STORIES, createInstallationSeed(crypto.getRandomValues(new Uint32Array(1))))
      await saveContentProgress(CITY_CAMPAIGN_PROGRESS_ID, campaign)
    } else if (!isValidCityCampaignProgress(CITY_STORIES, campaign)) {
      throw new Error('Data Petualangan Kota rusak atau berasal dari versi konten yang tidak didukung.')
    }
    progress.value = campaign
    selectedCityId.value = campaign.assignment.cityOrder.find((_, index) => isCityUnlocked(index)) ?? campaign.assignment.cityOrder[0] ?? ''
  } catch (cause) { error.value = toAppIpcError(cause, 'Petualangan Kota gagal dimuat.').message }
  finally { loading.value = false }
}

function playLevel(level: number) {
  const city = selectedCity.value
  const campaign = progress.value
  if (!city || !campaign) return
  const puzzleId = campaign.assignment.levelOrderByCity[city.id]?.[level - 1]
  if (!puzzleId) return
  const seed = cityLevelSeed(campaign.assignment.seed, city.id, puzzleId)
  void router.push({ path: '/classic', query: {
    difficulty: cityLevelDifficulty(level), start: '1', seed,
    contentId: CITY_CAMPAIGN_PROGRESS_ID, contentItemId: city.id, contentLevel: String(level),
  } })
}

onMounted(initialize)
</script>

<template>
  <main class="city-page">
    <StatusBanner v-if="error" kind="error" :message="error" />
    <p v-else-if="loading" class="empty-note">Menyiapkan peta kota offline…</p>
    <section v-if="progress" class="city-layout">
      <aside class="city-list panel-card" aria-label="Daftar kota">
        <p class="eyebrow">PETUALANGAN KOTA · 50 KOTA</p>
        <button v-for="(city, index) in orderedCities" :key="city.id" type="button" class="city-choice" :class="{ 'is-selected': city.id === selectedCityId }" :disabled="!isCityUnlocked(index)" @click="selectedCityId = city.id">
          <span class="city-index">{{ String(index + 1).padStart(2, '0') }}</span>
          <span>{{ city.name }}</span>
          <strong v-if="completedCitySet.has(city.id)" aria-label="Achievement diperoleh">★</strong>
          <span v-else-if="!isCityUnlocked(index)" aria-label="Terkunci">🔒</span>
        </button>
      </aside>
      <section v-if="selectedCity" class="city-detail">
        <header><p class="eyebrow">{{ selectedCity.country }} · {{ selectedCity.continent }}</p><h2>{{ selectedCity.name }}</h2><p>50 level Classic · Selesaikan semua level untuk membuka achievement kota dan petualangan berikutnya.</p></header>
        <CityIllustration :city="selectedCity" :revealed-count="selectedCityProgress.length" />
        <p class="city-progress">{{ selectedCityProgress.length }} / 50 keping terbuka <span v-if="completedCitySet.has(selectedCity.id)">· Achievement diperoleh</span></p>
        <div class="level-grid" aria-label="Level kota">
          <button v-for="level in 50" :key="level" type="button" class="level-button" :class="{ 'is-complete': selectedCityProgress.includes(level) }" @click="playLevel(level)">
            <span>{{ level }}</span><span v-if="selectedCityProgress.includes(level)" aria-label="Selesai">✓</span>
          </button>
        </div>
      </section>
    </section>
  </main>
</template>

<style scoped>
.city-page { display: grid; gap: 1rem; }
.city-layout { display: grid; grid-template-columns: minmax(14rem,.7fr) minmax(0,1.3fr); gap: 1rem; align-items: start; }
.panel-card,.city-detail { min-width: 0; padding: 1rem; border: 1px solid var(--color-line); border-radius: var(--radius-lg); background: var(--color-surface); box-shadow: var(--shadow-card); }
.city-list { display: grid; gap: .35rem; max-height: 75vh; overflow: auto; }
.city-choice { display: flex; gap: .55rem; align-items: center; width: 100%; min-height: 2.7rem; padding: .5rem; border: 1px solid transparent; border-radius: var(--radius-sm); background: transparent; color: var(--color-ink); text-align: left; }
.city-choice:disabled { opacity: .48; }
.city-choice.is-selected { border-color: var(--color-accent); background: var(--color-accent-soft); }
.city-index { color: var(--color-ink-muted); font-variant-numeric: tabular-nums; }
.city-choice strong { margin-left: auto; color: var(--color-accent); }
.city-detail { display: grid; gap: .8rem; }
.city-detail h2 { margin: .2rem 0; }
.city-detail header p:last-child { color: var(--color-ink-muted); }
.city-progress { margin: 0; color: var(--color-ink-muted); font-weight: 700; }
.level-grid { display: grid; grid-template-columns: repeat(10,minmax(0,1fr)); gap: .35rem; }
.level-button { display: flex; justify-content: space-between; align-items: center; min-width: 0; aspect-ratio: 1; padding: .25rem; border: 1px solid var(--color-line); border-radius: .4rem; background: var(--color-surface); color: var(--color-ink); font-size: .82rem; }
.level-button.is-complete { border-color: var(--color-accent); background: var(--color-accent-soft); color: var(--color-accent); font-weight: 800; }
@media (max-width: 760px) { .city-layout { grid-template-columns: 1fr; } .city-list { max-height: 14rem; grid-template-columns: repeat(2,minmax(0,1fr)); } .city-list .eyebrow { grid-column: 1/-1; } }
</style>
