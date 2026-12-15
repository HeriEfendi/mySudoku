<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import {
  CARD_COLLECTION_ID,
  CARD_COLLECTION_LEVELS,
  CARD_COLLECTION_PACKAGE_VERSION,
  EMPTY_CARD_COLLECTION_PROGRESS,
  validateCardCollectionPackage,
  type CardCollectionProgress,
} from '../api/cardCollection'
import { warmSeededClassicPuzzles } from '../../classic/api/classicGenerator'
import { loadContentProgress, saveContentProgress } from '../api/contentProgress'

const router = useRouter()
const progress = ref<CardCollectionProgress>(EMPTY_CARD_COLLECTION_PROGRESS)
const error = ref('')
const completeCount = computed(() => progress.value.completedLevels.length)
const totalCount = CARD_COLLECTION_LEVELS.length
const progressPercent = computed(() =>
  totalCount > 0 ? Math.round((completeCount.value / totalCount) * 100) : 0,
)
const unlocked = computed(() =>
  CARD_COLLECTION_LEVELS.every((level) => progress.value.completedLevels.includes(level.id)),
)

onMounted(async () => {
  if (!validateCardCollectionPackage(CARD_COLLECTION_LEVELS, CARD_COLLECTION_PACKAGE_VERSION)) {
    error.value = 'Paket Koleksi Kartu rusak atau versinya tidak didukung.'
    return
  }
  if (!isTauri()) return
  try {
    const stored = await loadContentProgress<CardCollectionProgress>(
      CARD_COLLECTION_ID,
      EMPTY_CARD_COLLECTION_PROGRESS,
    )
    progress.value = {
      completedLevels: stored.completedLevels.filter((id) =>
        CARD_COLLECTION_LEVELS.some((level) => level.id === id),
      ),
    }
    const nextTargets = CARD_COLLECTION_LEVELS.filter(
      (level) => !progress.value.completedLevels.includes(level.id),
    )
      .slice(0, 2)
      .map((level) => ({ difficulty: level.difficulty, seed: String(level.seed) }))
    void warmSeededClassicPuzzles(nextTargets).catch(() => undefined)
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Progres koleksi gagal dimuat.').message
  }
})

async function resetProgress() {
  try {
    await saveContentProgress(CARD_COLLECTION_ID, EMPTY_CARD_COLLECTION_PROGRESS)
    progress.value = EMPTY_CARD_COLLECTION_PROGRESS
    error.value = ''
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Progres koleksi gagal direset.').message
  }
}

function play(levelId: number, difficulty: string) {
  const seed = CARD_COLLECTION_LEVELS.find((level) => level.id === levelId)?.seed
  if (!seed) return
  void router.push({
    path: '/classic',
    query: {
      difficulty,
      seed: String(seed),
      start: '1',
      collection: CARD_COLLECTION_ID,
      collectionLevel: String(levelId),
    },
  })
}
</script>

<template>
  <main class="collection-page">
    <StatusBanner
      v-if="error"
      kind="error"
      :message="error"
      action-label="Reset progres lokal"
      @action="resetProgress"
    />

    <section class="collection-shell" aria-label="Koleksi Kartu">
      <aside class="collection-hero" :class="{ 'is-unlocked': unlocked }" aria-label="Ringkasan Koleksi">
        <div class="collection-hero__header">
          <p class="collection-hero__eyebrow">KOLEKSI KARTU · OFFLINE</p>
          <h2>Geometri Kecil</h2>
        </div>

        <div class="collection-stage">
          <div class="collection-art" aria-hidden="true">
            <svg viewBox="0 0 160 120">
              <path d="M20 93 50 39l17 30 18-42 55 66Z" />
              <circle cx="124" cy="27" r="13" />
              <path d="M28 97h112M39 86h91" />
            </svg>
          </div>

          <div class="collection-progress" aria-label="Progres koleksi">
            <div class="collection-progress__bar">
              <div class="collection-progress__fill" :style="{ width: `${progressPercent}%` }" />
            </div>
            <span class="collection-progress__label">
              ★ {{ completeCount }} / {{ totalCount }} selesai
            </span>
          </div>
        </div>

        <p class="collection-hero__desc">
          Sepuluh puzzle orisinal bertema pola dan bentuk untuk membuka kartu ilustrasi.
        </p>
      </aside>

      <section class="collection-panel" aria-label="Daftar level koleksi">
        <div class="level-grid" aria-label="Level koleksi">
          <article
            v-for="level in CARD_COLLECTION_LEVELS"
            :key="level.id"
            class="level-card"
            :class="{ 'is-completed': progress.completedLevels.includes(level.id) }"
          >
            <span class="level-number">{{ String(level.id).padStart(2, '0') }}</span>
            <div class="level-meta">
              <h3>{{ level.title }}</h3>
              <p>{{ level.difficulty }}</p>
            </div>
            <span
              v-if="progress.completedLevels.includes(level.id)"
              class="level-status"
              aria-label="Selesai"
            >
              ✓
            </span>
            <button class="secondary-button" type="button" @click="play(level.id, level.difficulty)">
              {{ progress.completedLevels.includes(level.id) ? 'Main lagi' : 'Main' }}
            </button>
          </article>
        </div>

        <section v-if="unlocked" class="reward-card" aria-label="Kartu ilustrasi terbuka">
          <div class="reward-art" aria-hidden="true">
            <svg viewBox="0 0 240 150">
              <path d="M34 126 68 61l22 40 30-66 52 91Z" />
              <path d="M45 126h146M77 99l13 2 30-66M120 35l15 32 13-2M180 126V90l-18-18" />
              <circle cx="185" cy="33" r="17" />
            </svg>
          </div>
          <div class="reward-info">
            <p class="eyebrow">KARTU TERBUKA</p>
            <h3>Penjaga Pola</h3>
            <p>Hadiah ilustrasi koleksi Geometri Kecil berhasil dibuka.</p>
          </div>
        </section>
      </section>
    </section>
  </main>
</template>

<style scoped>
.collection-page {
  display: grid;
  gap: 1rem;
}

.collection-shell {
  display: grid;
  grid-template-columns: minmax(16rem, 0.9fr) minmax(20rem, 1.45fr);
  overflow: hidden;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.collection-hero {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1.25rem;
  padding: clamp(1.25rem, 3vw, 1.75rem);
  background: linear-gradient(155deg, #165f5a 0%, #0f3f45 60%, #132c33 100%);
  color: #f3faf8;
}

.collection-hero__eyebrow {
  margin: 0 0 0.25rem;
  color: rgb(220 239 235 / 78%);
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.1em;
}

.collection-hero__header h2 {
  margin: 0;
  font-size: clamp(1.35rem, 2.5vw, 1.65rem);
}

.collection-stage {
  display: grid;
  justify-items: center;
  gap: 0.9rem;
}

.collection-art {
  width: 100%;
  max-width: 12.5rem;
  padding: 1rem;
  border: 1px solid rgb(255 255 255 / 16%);
  border-radius: var(--radius-md);
  background: rgb(255 255 255 / 10%);
}

.collection-art svg {
  display: block;
  width: 100%;
  fill: none;
  stroke: #84d0c0;
  stroke-width: 4;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.collection-hero.is-unlocked .collection-art svg {
  stroke: #fde68a;
}

.collection-progress {
  display: grid;
  gap: 0.35rem;
  width: 100%;
  max-width: 15rem;
  text-align: center;
}

.collection-progress__bar {
  height: 0.45rem;
  overflow: hidden;
  border-radius: 999px;
  background: rgb(255 255 255 / 18%);
}

.collection-progress__fill {
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, #84d0c0, #fbbf24);
  transition: width 0.25s ease;
}

.collection-progress__label {
  color: rgb(237 244 242 / 90%);
  font-size: 0.8rem;
  font-weight: 600;
}

.collection-hero__desc {
  margin: 0;
  padding-top: 0.9rem;
  border-top: 1px solid rgb(255 255 255 / 16%);
  color: rgb(220 239 235 / 80%);
  font-size: 0.85rem;
  line-height: 1.45;
}

.collection-panel {
  display: grid;
  gap: 1rem;
  align-content: start;
  padding: clamp(1.15rem, 3vw, 1.6rem);
}

.level-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 15.5rem), 1fr));
  gap: 0.65rem;
}

.level-card {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  min-width: 0;
  padding: 0.7rem 0.85rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  transition: border-color 0.15s ease, background-color 0.15s ease;
}

.level-card.is-completed {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
}

.level-meta {
  min-width: 0;
}

.level-card h3 {
  margin: 0;
  font-size: 0.94rem;
}

.level-card p {
  margin: 0.15rem 0 0;
  color: var(--color-ink-muted);
  font-size: 0.8rem;
  text-transform: capitalize;
}

.level-number {
  color: var(--color-accent);
  font-weight: 800;
  font-variant-numeric: tabular-nums;
}

.level-status {
  margin-left: auto;
  color: var(--color-accent);
  font-size: 1.1rem;
  font-weight: 900;
}

.level-card button {
  margin-left: auto;
  min-height: 2.35rem;
  padding: 0.4rem 0.85rem;
  font-size: 0.85rem;
}

.level-status + button {
  margin-left: 0.25rem;
}

.reward-card {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 1rem;
  padding: 1rem;
  border: 1px solid var(--color-accent);
  border-radius: var(--radius-md);
  background: var(--color-accent-soft);
}

.reward-art {
  width: 9rem;
  flex: 0 0 9rem;
  padding: 0.75rem;
  border-radius: var(--radius-sm);
  background: var(--color-surface);
}

.reward-art svg {
  display: block;
  width: 100%;
  fill: none;
  stroke: var(--color-accent);
  stroke-width: 3;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.reward-info h3 {
  margin: 0.15rem 0 0.25rem;
}

.reward-info p:last-child {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.88rem;
}

@media (max-width: 760px) {
  .collection-shell {
    grid-template-columns: 1fr;
  }
}
</style>
