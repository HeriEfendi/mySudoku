<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { warmSeededClassicPuzzles } from '../../classic/api/classicGenerator'
import FeatureShell from '../../../shared/ui/FeatureShell.vue'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { saveContentProgress } from '../../../shared/api/contentProgress'
import { cityIllustrationUrl } from '../api/cityArtwork'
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
const activeTab = ref<'map' | 'gallery'>('map')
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
const unlockedCards = computed(() =>
  orderedCities.value.filter((city) => completedCitySet.value.has(city.id)),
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
  <main class="page-stack">
    <StatusBanner
      v-if="error"
      kind="error"
      :message="error"
      :action-label="canReset ? 'Reset progres lokal' : undefined"
      @action="resetCampaign"
    />
    <p v-else-if="loading" class="empty-note">Menyiapkan peta kota offline…</p>

    <FeatureShell
      v-if="progress"
      eyebrow="PETUALANGAN KOTA · 50 KOTA"
      title="Petualangan Kota"
      hero-aria-label="Daftar kota"
      panel-aria-label="Detail kota terpilih"
      :sidebar-layout="true"
    >
      <template #hero-header-extra>
        <div class="feature-progress city-progress" aria-label="Progres keseluruhan kota">
          <div class="feature-progress__bar">
            <div
              class="feature-progress__fill"
              :style="{ width: `${campaignProgressPercent}%` }"
            />
          </div>
          <span class="feature-progress__label">
            ★ {{ totalCompletedCities }} / {{ totalCitiesCount }} kota
          </span>
        </div>
      </template>

      <template #hero>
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
            @click="selectedCityId = city.id; activeTab = 'map'"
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
      </template>

      <div class="city-tabs" role="tablist" aria-label="Tampilan Petualangan Kota">
        <button
          type="button"
          role="tab"
          class="city-tab"
          :class="{ 'is-active': activeTab === 'map' }"
          :aria-selected="activeTab === 'map'"
          @click="activeTab = 'map'"
        >
          Peta Level
        </button>
        <button
          type="button"
          role="tab"
          class="city-tab"
          :class="{ 'is-active': activeTab === 'gallery' }"
          :aria-selected="activeTab === 'gallery'"
          @click="activeTab = 'gallery'"
        >
          Galeri Kartu ({{ totalCompletedCities }}/{{ totalCitiesCount }})
        </button>
      </div>

      <template v-if="activeTab === 'map' && selectedCity">
        <header class="city-detail__header">
          <div>
            <p class="eyebrow">{{ selectedCity.country }} · {{ selectedCity.continent }}</p>
            <h3>{{ selectedCity.name }}</h3>
          </div>
          <div class="city-milestones" aria-label="Target bintang kota">
            <span class="milestone-pill" :class="{ 'is-done': isNextCityUnlocked }">
              <template v-if="isNextCityUnlocked">
                ✓ Kota berikut terbuka ({{ CITY_UNLOCK_THRESHOLD }} ★)
              </template>
              <template v-else>
                🔓 {{ Math.min(selectedCityStars, CITY_UNLOCK_THRESHOLD) }}/{{ CITY_UNLOCK_THRESHOLD }} ★ Buka kota berikut
              </template>
            </span>
            <span class="milestone-pill" :class="{ 'is-trophy': hasSelectedCityTrophy }">
              <template v-if="hasSelectedCityTrophy">
                🏆 Piala Kota ({{ CITY_TROPHY_THRESHOLD }}/{{ CITY_TROPHY_THRESHOLD }} ★)
              </template>
              <template v-else>
                🏆 {{ selectedCityStars }}/{{ CITY_TROPHY_THRESHOLD }} ★ Piala kota
              </template>
            </span>
          </div>
        </header>

        <CityIllustration
          :city="selectedCity"
          :completed-levels="selectedCityProgress"
          :interactive="true"
          @select-level="playLevel"
        />

        <section
          v-if="hasSelectedCityTrophy"
          class="city-reward-card"
          aria-label="Kartu kota terbuka"
        >
          <img
            v-if="cityIllustrationUrl(selectedCity.id)"
            :src="cityIllustrationUrl(selectedCity.id) ?? ''"
            :alt="`${selectedCity.landmark}, ${selectedCity.name}`"
            class="city-reward-card__img"
          />
          <div class="city-reward-card__body">
            <p class="eyebrow">KARTU KOTA TERBUKA</p>
            <h4>{{ selectedCity.landmark }}</h4>
            <p>Kartu ilustrasi {{ selectedCity.name }} ({{ selectedCity.country }}) telah masuk ke Galeri Kartu.</p>
          </div>
        </section>
      </template>

      <section v-else-if="activeTab === 'gallery'" class="city-gallery" aria-label="Galeri Kartu Kota">
        <p v-if="unlockedCards.length === 0" class="empty-note">
          Selesaikan seluruh 50 level di sebuah kota untuk membuka kartu ilustrasinya ke galeri.
        </p>
        <div v-else class="city-gallery__grid">
          <button
            v-for="city in unlockedCards"
            :key="city.id"
            type="button"
            class="city-gallery-card"
            @click="selectedCityId = city.id; activeTab = 'map'"
          >
            <img
              v-if="cityIllustrationUrl(city.id)"
              :src="cityIllustrationUrl(city.id) ?? ''"
              :alt="`${city.landmark}, ${city.name}`"
            />
            <div class="city-gallery-card__meta">
              <p class="eyebrow">{{ city.country }}</p>
              <h4>{{ city.name }}</h4>
              <p>{{ city.landmark }}</p>
            </div>
          </button>
        </div>
      </section>
    </FeatureShell>
  </main>
</template>

<style scoped>
.city-progress {
  margin-inline: 0;
  max-width: none;
  text-align: left;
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

.city-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}

.city-tab {
  padding: 0.45rem 0.9rem;
  border: 1px solid var(--color-line);
  border-radius: 999px;
  background: var(--color-surface);
  color: var(--color-ink-muted);
  font-size: 0.86rem;
  font-weight: 600;
  transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease;
}

.city-tab.is-active {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent-ink);
}

.city-reward-card {
  display: grid;
  grid-template-columns: minmax(7rem, 11rem) minmax(0, 1fr);
  gap: 0.9rem;
  align-items: center;
  padding: 0.85rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-md);
  background: var(--color-surface-muted);
}

.city-reward-card__img {
  width: 100%;
  aspect-ratio: 8 / 5;
  object-fit: cover;
  border-radius: var(--radius-sm);
}

.city-reward-card__body h4,
.city-gallery-card__meta h4 {
  margin: 0.15rem 0 0.25rem;
  font-size: 1rem;
}

.city-reward-card__body p,
.city-gallery-card__meta p {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.86rem;
  line-height: 1.4;
}

.city-gallery__grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
  gap: 0.85rem;
}

.city-gallery-card {
  display: grid;
  overflow: hidden;
  padding: 0;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  color: inherit;
  text-align: left;
  transition: transform 0.15s ease, border-color 0.15s ease;
}

.city-gallery-card:hover {
  transform: translateY(-2px);
  border-color: var(--color-accent);
}

.city-gallery-card img {
  width: 100%;
  aspect-ratio: 8 / 5;
  object-fit: cover;
}

.city-gallery-card__meta {
  padding: 0.7rem 0.8rem;
}

@media (max-width: 560px) {
  .city-reward-card {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 760px) {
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
