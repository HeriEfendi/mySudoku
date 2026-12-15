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
  CITY_TROPHY_THRESHOLD,
  CITY_UNLOCK_THRESHOLD,
  cityLevelDifficulty,
  cityLevelSeed,
  isCityUnlockedAt,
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
const orderedCities = computed(() =>
  (progress.value?.assignment.cityOrder ?? []).flatMap((id) => {
    const city = citiesById.get(id)
    return city ? [city] : []
  }),
)
const selectedCity = computed(() => citiesById.get(selectedCityId.value) ?? orderedCities.value[0])
const selectedCityProgress = computed(
  () => progress.value?.completedLevelsByCity[selectedCityId.value] ?? [],
)
const completedCitySet = computed(
  () => new Set(progress.value?.achievements.map((id) => id.replace(/^city-/, '')) ?? []),
)
const totalCompletedCities = computed(() => completedCitySet.value.size)
const totalCitiesCount = computed(() => orderedCities.value.length || 50)
const campaignProgressPercent = computed(() =>
  totalCitiesCount.value > 0
    ? Math.round((totalCompletedCities.value / totalCitiesCount.value) * 100)
    : 0,
)
const selectedCityStars = computed(() => selectedCityProgress.value.length)
const isNextCityUnlocked = computed(() => selectedCityStars.value >= CITY_UNLOCK_THRESHOLD)
const hasSelectedCityTrophy = computed(() => selectedCityStars.value >= CITY_TROPHY_THRESHOLD)
const isCityUnlocked = (index: number) =>
  progress.value ? isCityUnlockedAt(progress.value, index) : index === 0
const cityStarsCount = (cityId: string) => progress.value?.completedLevelsByCity[cityId]?.length ?? 0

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
    selectedCityId.value =
      campaign.assignment.cityOrder.find((_, index) => isCityUnlocked(index)) ??
      campaign.assignment.cityOrder[0] ??
      ''
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Petualangan Kota gagal dimuat.').message
    canReset.value = true
  } finally {
    loading.value = false
  }
}

async function resetCampaign() {
  try {
    await saveContentProgress(CITY_CAMPAIGN_PROGRESS_ID, null)
    progress.value = null
    selectedCityId.value = ''
    error.value = ''
    canReset.value = false
    await initialize()
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Progres Petualangan Kota gagal direset.').message
  }
}

function playLevel(level: number) {
  const city = selectedCity.value
  const campaign = progress.value
  if (!city || !campaign || level < 1 || level > 50) return
  const puzzleId = campaign.assignment.levelOrderByCity[city.id]?.[level - 1]
  if (!puzzleId) return
  const seed = cityLevelSeed(campaign.assignment.seed, city.id, puzzleId)
  void router.push({
    path: '/classic',
    query: {
      difficulty: cityLevelDifficulty(level),
      start: '1',
      seed,
      contentId: CITY_CAMPAIGN_PROGRESS_ID,
      contentItemId: city.id,
      contentLevel: String(level),
    },
  })
}

onMounted(initialize)

watch(
  [selectedCity, selectedCityProgress, progress],
  ([city, completed, campaign]) => {
    if (!city || !campaign) return
    const completedSet = new Set(completed)
    const targets = Array.from({ length: 50 }, (_, index) => index + 1)
      .filter((lvl) => !completedSet.has(lvl))
      .slice(0, 3)
      .flatMap((lvl) => {
        const puzzleId = campaign.assignment.levelOrderByCity[city.id]?.[lvl - 1]
        if (!puzzleId) return []
        return [
          {
            difficulty: cityLevelDifficulty(lvl),
            seed: cityLevelSeed(campaign.assignment.seed, city.id, puzzleId),
          },
        ]
      })
    void warmSeededClassicPuzzles(targets).catch(() => undefined)
  },
  { immediate: true },
)
</script>

<template>
  <main class="city-page">
    <StatusBanner
      v-if="error"
      kind="error"
      :message="error"
      :action-label="canReset ? 'Reset progres lokal' : undefined"
      @action="resetCampaign"
    />
    <p v-else-if="loading" class="empty-note">Menyiapkan peta kota offline…</p>
    <section v-if="progress" class="city-shell" aria-label="Petualangan Kota">
      <aside class="city-sidebar" aria-label="Daftar kota">
        <header class="city-sidebar__header">
          <p class="city-sidebar__eyebrow">PETUALANGAN KOTA · 50 KOTA</p>
          <h2>Petualangan Kota</h2>
          <div class="city-progress" aria-label="Progres keseluruhan kota">
            <div class="city-progress__bar">
              <div
                class="city-progress__fill"
                :style="{ width: `${campaignProgressPercent}%` }"
              />
            </div>
            <span class="city-progress__label">
              ★ {{ totalCompletedCities }} / {{ totalCitiesCount }} kota
            </span>
          </div>
        </header>

        <div class="city-list" role="list">
          <button
            v-for="(city, index) in orderedCities"
            :key="city.id"
            type="button"
            class="city-choice"
            :class="{
              'is-selected': city.id === selectedCityId,
              'is-completed': completedCitySet.has(city.id),
            }"
            :disabled="!isCityUnlocked(index)"
            @click="selectedCityId = city.id"
          >
            <span class="city-index">{{ String(index + 1).padStart(2, '0') }}</span>
            <span class="city-name">{{ city.name }}</span>
            <span v-if="!isCityUnlocked(index)" class="city-status-lock" aria-label="Terkunci">
              🔒
            </span>
            <span
              v-else
              class="city-stars-badge"
              :class="{
                'is-trophy': completedCitySet.has(city.id),
                'is-next-open': cityStarsCount(city.id) >= CITY_UNLOCK_THRESHOLD,
              }"
              :aria-label="`${cityStarsCount(city.id)} dari ${CITY_TROPHY_THRESHOLD} bintang`"
            >
              <template v-if="completedCitySet.has(city.id)">🏆</template>
              <template v-else>★</template>
              {{ cityStarsCount(city.id) }}/{{ CITY_TROPHY_THRESHOLD }}
            </span>
          </button>
        </div>
      </aside>

      <section v-if="selectedCity" class="city-detail" aria-label="Detail kota terpilih">
        <header class="city-detail__header">
          <div>
            <p class="eyebrow">{{ selectedCity.country }} · {{ selectedCity.continent }}</p>
            <h3>{{ selectedCity.name }}</h3>
          </div>
          <div class="city-milestones" aria-label="Target bintang kota">
            <span
              class="milestone-pill"
              :class="{ 'is-done': isNextCityUnlocked }"
            >
              <template v-if="isNextCityUnlocked">✓ Kota berikut terbuka ({{ CITY_UNLOCK_THRESHOLD }} ★)</template>
              <template v-else>🔓 {{ Math.min(selectedCityStars, CITY_UNLOCK_THRESHOLD) }}/{{ CITY_UNLOCK_THRESHOLD }} ★ Buka kota berikut</template>
            </span>
            <span
              class="milestone-pill"
              :class="{ 'is-trophy': hasSelectedCityTrophy }"
            >
              <template v-if="hasSelectedCityTrophy">🏆 Piala Kota ({{ CITY_TROPHY_THRESHOLD }}/{{ CITY_TROPHY_THRESHOLD }} ★)</template>
              <template v-else>🏆 {{ selectedCityStars }}/{{ CITY_TROPHY_THRESHOLD }} ★ Piala kota</template>
            </span>
          </div>
        </header>

        <CityIllustration
          :city="selectedCity"
          :completed-levels="selectedCityProgress"
          :interactive="true"
          @select-level="playLevel"
        />
      </section>
    </section>
  </main>
</template>

<style scoped>
.city-page {
  display: grid;
  gap: 1rem;
}

.city-shell {
  display: grid;
  grid-template-columns: minmax(15rem, 0.72fr) minmax(0, 1.35fr);
  overflow: hidden;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.city-sidebar {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  min-width: 0;
  padding: clamp(1.15rem, 2.8vw, 1.55rem);
  background: linear-gradient(155deg, #165f5a 0%, #0f3f45 60%, #132c33 100%);
  color: #f3faf8;
}

.city-sidebar__header {
  display: grid;
  gap: 0.45rem;
}

.city-sidebar__eyebrow {
  margin: 0;
  color: rgb(220 239 235 / 78%);
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.1em;
}

.city-sidebar__header h2 {
  margin: 0;
  font-size: clamp(1.3rem, 2.3vw, 1.55rem);
}

.city-progress {
  display: grid;
  gap: 0.35rem;
  margin-top: 0.25rem;
}

.city-progress__bar {
  height: 0.42rem;
  overflow: hidden;
  border-radius: 999px;
  background: rgb(255 255 255 / 18%);
}

.city-progress__fill {
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, #84d0c0, #fbbf24);
  transition: width 0.25s ease;
}

.city-progress__label {
  color: rgb(237 244 242 / 90%);
  font-size: 0.78rem;
  font-weight: 600;
}

.city-list {
  display: grid;
  gap: 0.3rem;
  max-height: 29rem;
  padding-right: 0.25rem;
  overflow-y: auto;
  scrollbar-width: thin;
  scrollbar-color: rgb(255 255 255 / 26%) transparent;
}

.city-choice {
  display: flex;
  gap: 0.55rem;
  align-items: center;
  width: 100%;
  min-height: 2.55rem;
  padding: 0.45rem 0.65rem;
  border: 1px solid transparent;
  border-radius: var(--radius-sm);
  background: rgb(255 255 255 / 6%);
  color: #edf4f2;
  font-size: 0.9rem;
  text-align: left;
  transition: background-color 0.15s ease, border-color 0.15s ease, opacity 0.15s ease;
}

.city-choice:hover:not(:disabled):not(.is-selected) {
  background: rgb(255 255 255 / 14%);
}

.city-choice:disabled {
  cursor: not-allowed;
  opacity: 0.42;
}

.city-choice.is-selected {
  border-color: rgb(255 255 255 / 45%);
  background: rgb(255 255 255 / 22%);
  font-weight: 700;
}

.city-index {
  color: rgb(220 239 235 / 72%);
  font-size: 0.78rem;
  font-variant-numeric: tabular-nums;
}

.city-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.city-status-lock,
.city-stars-badge {
  flex: 0 0 auto;
  margin-left: auto;
  font-size: 0.78rem;
  font-variant-numeric: tabular-nums;
}

.city-stars-badge {
  padding: 0.14rem 0.45rem;
  border-radius: 999px;
  background: rgb(255 255 255 / 12%);
  color: rgb(237 244 242 / 90%);
  font-weight: 700;
}

.city-stars-badge.is-next-open {
  background: rgb(132 208 192 / 22%);
  color: #a7f3d0;
}

.city-stars-badge.is-trophy {
  background: rgb(251 191 36 / 24%);
  color: #fde68a;
}

.city-detail {
  display: flex;
  flex-direction: column;
  gap: 0.9rem;
  min-width: 0;
  padding: clamp(1.15rem, 3vw, 1.6rem);
}

.city-detail__header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.65rem;
}

.city-detail__header h3 {
  margin: 0.1rem 0 0;
  font-size: clamp(1.2rem, 2.2vw, 1.45rem);
}

.city-milestones {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}

.milestone-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.32rem 0.65rem;
  border: 1px solid var(--color-line);
  border-radius: 999px;
  background: var(--color-surface-muted);
  color: var(--color-ink-muted);
  font-size: 0.78rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}

.milestone-pill.is-done {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.milestone-pill.is-trophy {
  border-color: #d97706;
  background: rgb(251 191 36 / 18%);
  color: #b45309;
}

:root[data-theme='dark'] .milestone-pill.is-trophy {
  color: #fde68a;
}

@media (max-width: 760px) {
  .city-shell {
    grid-template-columns: minmax(0, 1fr);
  }

  .city-list {
    max-height: 12.5rem;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 480px) {
  .city-list {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
