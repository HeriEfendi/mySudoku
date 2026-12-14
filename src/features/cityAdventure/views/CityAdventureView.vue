<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { warmSeededClassicPuzzles } from '../../classic/api/classicGenerator'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { saveContentProgress } from '../../collections/api/contentProgress'
import CityIllustration from '../ui/CityIllustration.vue'
import { CITY_STORIES, validateCityStories } from '../api/cityStories'
import {
  CITY_CAMPAIGN_PROGRESS_ID,
  cityLevelDifficulty,
  cityLevelSeed,
  type CityCampaignProgress,
} from '../api/cityCampaign'
import { initializeCityCampaign } from '../api/cityCampaignStorage'

const router = useRouter()
const progress = ref<CityCampaignProgress | null>(null)
const selectedCityId = ref('')
const error = ref('')
const loading = ref(false)
const canReset = ref(false)
const citiesById = new Map(CITY_STORIES.map((city) => [city.id, city]))
const orderedCities = computed(() => (progress.value?.assignment.cityOrder ?? []).flatMap((id) => {
  const city = citiesById.get(id)
  return city ? [city] : []
}))
const selectedCity = computed(() => citiesById.get(selectedCityId.value) ?? orderedCities.value[0])
const selectedCityProgress = computed(() => progress.value?.completedLevelsByCity[selectedCityId.value] ?? [])
const nextLevel = computed(() => selectedCityProgress.value.length + 1)
const completedCitySet = computed(() => new Set(progress.value?.achievements.map((id) => id.replace(/^city-/, '')) ?? []))
const isCityUnlocked = (index: number) => index === 0 || completedCitySet.value.has(orderedCities.value[index - 1]?.id ?? '')

async function initialize() {
  if (!validateCityStories(CITY_STORIES)) {
    error.value = 'Paket Petualangan Kota tidak valid.'
    canReset.value = false
    return
  }
  loading.value = true
  try {
    const campaign = await initializeCityCampaign()
    if (!campaign) return
    progress.value = campaign
    selectedCityId.value = campaign.assignment.cityOrder.find((_, index) => isCityUnlocked(index)) ?? campaign.assignment.cityOrder[0] ?? ''
  } catch (cause) { error.value = toAppIpcError(cause, 'Petualangan Kota gagal dimuat.').message; canReset.value = true }
  finally { loading.value = false }
}

async function resetCampaign() {
  try {
    await saveContentProgress(CITY_CAMPAIGN_PROGRESS_ID, null)
    progress.value = null
    selectedCityId.value = ''
    error.value = ''
    canReset.value = false
    await initialize()
  } catch (cause) { error.value = toAppIpcError(cause, 'Progres Petualangan Kota gagal direset.').message }
}

function playLevel(level: number) {
  const city = selectedCity.value
  const campaign = progress.value
  if (!city || !campaign || level > nextLevel.value) return
  const puzzleId = campaign.assignment.levelOrderByCity[city.id]?.[level - 1]
  if (!puzzleId) return
  const seed = cityLevelSeed(campaign.assignment.seed, city.id, puzzleId)
  void router.push({ path: '/classic', query: {
    difficulty: cityLevelDifficulty(level), start: '1', seed,
    contentId: CITY_CAMPAIGN_PROGRESS_ID, contentItemId: city.id, contentLevel: String(level),
  } })
}

onMounted(initialize)

watch(
  [selectedCity, nextLevel, progress],
  ([city, level, campaign]) => {
    if (!city || !campaign || level > 50) return
    const targets = [level, level + 1]
      .filter((lvl) => lvl <= 50)
      .flatMap((lvl) => {
        const puzzleId = campaign.assignment.levelOrderByCity[city.id]?.[lvl - 1]
        if (!puzzleId) return []
        return [{ difficulty: cityLevelDifficulty(lvl), seed: cityLevelSeed(campaign.assignment.seed, city.id, puzzleId) }]
      })
    void warmSeededClassicPuzzles(targets).catch(() => undefined)
  },
  { immediate: true },
)
</script>

<template>
  <main class="city-page">
    <StatusBanner v-if="error" kind="error" :message="error" :action-label="canReset ? 'Reset progres lokal' : undefined" @action="resetCampaign" />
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
        <p v-if="completedCitySet.has(selectedCity.id)" class="city-achievement">★ Achievement kota diperoleh</p>
        <div class="level-grid" aria-label="Level kota">
          <button v-for="level in 50" :key="level" type="button" class="level-button" :class="{ 'is-complete': selectedCityProgress.includes(level), 'is-current': level === nextLevel && !selectedCityProgress.includes(level) }" :aria-label="`Level ${level}${selectedCityProgress.includes(level) ? ', selesai' : level === nextLevel ? ', siap dimainkan' : ', terkunci'}`" :disabled="level > nextLevel" @click="playLevel(level)">
            <span>{{ level }}</span><span v-if="selectedCityProgress.includes(level)" aria-hidden="true">✓</span><span v-else-if="level > nextLevel" class="level-lock" aria-hidden="true">·</span>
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
.city-achievement { margin: -.25rem 0 0; color: var(--color-accent); font-size: .84rem; font-weight: 750; }
.level-grid { display: grid; grid-template-columns: repeat(10,minmax(0,1fr)); gap: .4rem; }
.level-button { display: grid; place-items: center; position: relative; min-width: 0; aspect-ratio: 1; padding: .2rem; border: 1px solid var(--color-line); border-radius: .65rem; background: var(--color-surface); color: var(--color-ink); font-size: .84rem; font-weight: 650; font-variant-numeric: tabular-nums; transition: border-color 150ms ease, background 150ms ease, transform 150ms ease; }
.level-button:hover:not(:disabled) { transform: translateY(-1px); border-color: var(--color-accent); }
.level-button:disabled { color: var(--color-ink-muted); opacity: .48; }
.level-button.is-complete { border-color: var(--color-accent); background: var(--color-accent-soft); color: var(--color-accent); font-weight: 800; }
.level-button.is-current { outline: 2px solid var(--color-accent); outline-offset: 1px; }
.level-lock { position: absolute; top: .1rem; right: .25rem; color: var(--color-ink-muted); }
@media (max-width: 760px) { .city-layout { grid-template-columns: minmax(0, 1fr); } .city-list { max-height: 14rem; grid-template-columns: repeat(2,minmax(0,1fr)); } .city-list .eyebrow { grid-column: 1/-1; } }
@media (max-width: 760px) { .level-grid { grid-template-columns: repeat(5,minmax(0,1fr)); gap: .55rem; } .level-button { border-radius: .75rem; font-size: .92rem; } }
@media (max-width: 480px) { .city-list { grid-template-columns: minmax(0, 1fr); } }
</style>
