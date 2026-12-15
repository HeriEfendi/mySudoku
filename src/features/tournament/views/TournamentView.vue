<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import {
  CLASSIC_DIFFICULTY_OPTIONS,
  classicDifficultyLabel,
  warmSeededClassicPuzzles,
  type ClassicDifficulty,
} from '../../classic/api/classicGenerator'
import { loadContentProgress, saveContentProgress } from '../../collections/api/contentProgress'
import { loadActiveGame } from '../../classic/api/gameStorage'
import {
  createTournamentProgress,
  isValidTournamentProgress,
  nextTournamentRound,
  TOURNAMENT_PROGRESS_ID,
  tournamentMedal,
  tournamentTotal,
  type TournamentProgress,
} from '../api/tournament'

const router = useRouter()
const difficulty = ref<ClassicDifficulty>('easy')
const progress = ref<TournamentProgress | null>(null)
const error = ref('')
const loading = ref(false)
const total = computed(() => (progress.value ? tournamentTotal(progress.value) : 0))
const nextRound = computed(() => (progress.value ? nextTournamentRound(progress.value) : null))
const medal = computed(() =>
  progress.value && nextRound.value === null ? tournamentMedal(total.value) : null,
)
const activeDifficultyLabel = computed(() =>
  classicDifficultyLabel(
    (progress.value && nextRound.value !== null
      ? progress.value.difficulty
      : difficulty.value) as ClassicDifficulty,
  ),
)

async function persist(next: TournamentProgress) {
  await saveContentProgress(TOURNAMENT_PROGRESS_ID, next)
  progress.value = next
}

async function load() {
  if (!isTauri()) return
  try {
    const stored = await loadContentProgress<TournamentProgress | null>(
      TOURNAMENT_PROGRESS_ID,
      null,
    )
    if (stored && !isValidTournamentProgress(stored)) {
      throw new Error('Data turnamen lokal rusak atau tidak didukung.')
    }
    if (stored) {
      progress.value = stored
      const round = nextTournamentRound(stored)
      const roundSeed = round !== null ? stored.roundSeeds[round - 1] : undefined
      if (roundSeed) {
        void warmSeededClassicPuzzles([
          { difficulty: stored.difficulty, seed: roundSeed },
        ]).catch(() => undefined)
      }
    }
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Turnamen lokal gagal dimuat.').message
  }
}

async function startNew() {
  if (!isTauri() || loading.value) return
  if (progress.value && nextRound.value !== null) return
  loading.value = true
  error.value = ''
  try {
    const seed = String(crypto.getRandomValues(new Uint32Array(1))[0] ?? 1)
    const run = createTournamentProgress(seed, difficulty.value)
    await persist(run)
    const remainingTargets = run.roundSeeds
      .slice(1)
      .map((roundSeed) => ({ difficulty: run.difficulty, seed: roundSeed }))
    void warmSeededClassicPuzzles(remainingTargets).catch(() => undefined)
    await openRound(run, 1)
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Turnamen gagal dimulai.').message
  } finally {
    loading.value = false
  }
}

async function openRound(run: TournamentProgress, round: number) {
  const seed = run.roundSeeds[round - 1]
  if (!seed) return
  await router.push({
    path: '/classic',
    query: {
      start: '1',
      difficulty: run.difficulty,
      seed,
      contentId: TOURNAMENT_PROGRESS_ID,
      contentItemId: run.runId,
      contentLevel: String(round),
    },
  })
}

async function continueRun() {
  const run = progress.value
  const round = nextRound.value
  if (!run || round === null) return
  try {
    const active = await loadActiveGame('classic')
    if (
      active &&
      !active.completed &&
      active.contentId === TOURNAMENT_PROGRESS_ID &&
      active.contentItemId === run.runId &&
      active.contentLevel === round
    ) {
      await router.push({
        path: '/classic',
        query: {
          contentId: TOURNAMENT_PROGRESS_ID,
          contentItemId: run.runId,
          contentLevel: String(round),
        },
      })
      return
    }
    await openRound(run, round)
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Ronde turnamen gagal dipulihkan.').message
  }
}

async function resetTournament() {
  try {
    await saveContentProgress(TOURNAMENT_PROGRESS_ID, null)
    progress.value = null
    error.value = ''
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Progres turnamen gagal direset.').message
  }
}

onMounted(load)
</script>

<template>
  <main class="tournament-page">
    <StatusBanner
      v-if="error"
      kind="error"
      :message="error"
      action-label="Reset data turnamen"
      @action="resetTournament"
    />

    <section class="tournament-shell" aria-label="Turnamen Lokal">
      <aside class="tournament-hero" aria-label="Ringkasan Turnamen">
        <div class="tournament-hero__header">
          <p class="tournament-hero__eyebrow">TURNAMEN LOKAL · OFFLINE</p>
          <h2>Tiga Ronde, Satu Skor</h2>
        </div>

        <div class="tournament-stage">
          <div class="tournament-glow" aria-hidden="true" />
          <div class="tournament-emblem" aria-hidden="true">
            <span v-if="nextRound === null && progress" class="emblem-medal">
              {{ medal === 'gold' ? '🏅' : medal === 'silver' ? '🥈' : medal === 'bronze' ? '🥉' : '◇' }}
            </span>
            <span v-else class="emblem-medal">♜</span>
          </div>
          <p class="tournament-stage__status">
            <template v-if="progress && nextRound !== null">
              Ronde {{ nextRound }} dari 3 sedang berjalan
            </template>
            <template v-else-if="progress && nextRound === null">
              {{
                medal
                  ? `Medali ${medal === 'gold' ? 'Emas' : medal === 'silver' ? 'Perak' : 'Perunggu'}`
                  : 'Turnamen Selesai'
              }}
            </template>
            <template v-else>Siap memulai 3 ronde</template>
          </p>
        </div>

        <dl class="tournament-summary-grid">
          <div>
            <dt>Kesulitan</dt>
            <dd>{{ activeDifficultyLabel }}</dd>
          </div>
          <div>
            <dt>Total Skor</dt>
            <dd>{{ total }} / 4500</dd>
          </div>
        </dl>
      </aside>

      <section class="tournament-panel" aria-label="Pengaturan dan Progres Turnamen">
        <div v-if="!progress || nextRound === null" class="config-group">
          <h3>Pilih Tingkat Turnamen</h3>
          <DifficultyPicker
            v-model="difficulty"
            :options="CLASSIC_DIFFICULTY_OPTIONS"
            aria-label="Tingkat Turnamen"
          />
          <button class="primary-button action-button" type="button" :disabled="loading" @click="startNew">
            {{ loading ? 'Menyiapkan…' : progress ? 'Mulai turnamen baru' : 'Mulai turnamen' }}
          </button>
        </div>

        <div v-else class="config-group">
          <h3>Turnamen Berjalan</h3>
          <p class="running-meta">
            Ronde {{ nextRound }} dari 3 · Tingkat {{ activeDifficultyLabel }}
          </p>
          <button class="primary-button action-button" type="button" @click="continueRun">
            Lanjutkan ronde {{ nextRound }}
          </button>
        </div>

        <section v-if="progress" class="round-grid" aria-label="Hasil ronde">
          <article
            v-for="(result, index) in progress.results"
            :key="index"
            class="round-card"
            :class="{ 'is-done': !!result }"
          >
            <strong>Ronde {{ index + 1 }}</strong>
            <template v-if="result">
              <span>{{ result.solved ? 'Selesai' : 'Tidak selesai' }}</span>
              <b>{{ result.score }} poin</b>
            </template>
            <span v-else>Belum dimainkan</span>
          </article>
        </section>

        <section v-if="nextRound === null && progress" class="medal-result" aria-live="polite">
          <span class="medal-icon" aria-hidden="true">
            {{ medal === 'gold' ? '🏅' : medal === 'silver' ? '🥈' : medal === 'bronze' ? '🥉' : '◇' }}
          </span>
          <div>
            <h3>
              {{
                medal
                  ? `Medali ${medal === 'gold' ? 'Emas' : medal === 'silver' ? 'Perak' : 'Perunggu'}`
                  : 'Turnamen selesai'
              }}
            </h3>
            <p>Total skor: <strong>{{ total }} / 4500</strong></p>
          </div>
        </section>

        <details class="score-rules">
          <summary>Aturan skor dan medali</summary>
          <p>
            Ronde selesai: 1.000 poin + bonus waktu maksimal 500 (berkurang 1 tiap 30 detik) − 100
            poin per petunjuk. Ronde tidak selesai bernilai 0. Bronze mulai 1.800, Silver 3.000,
            Gold 4.200 poin.
          </p>
        </details>
      </section>
    </section>
  </main>
</template>

<style scoped>
.tournament-page {
  display: grid;
  gap: 1rem;
}

.tournament-shell {
  display: grid;
  grid-template-columns: minmax(16rem, 0.95fr) minmax(20rem, 1.35fr);
  overflow: hidden;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.tournament-hero {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1.25rem;
  padding: clamp(1.25rem, 3vw, 1.75rem);
  background: linear-gradient(155deg, #165f5a 0%, #0f3f45 60%, #132c33 100%);
  color: #f3faf8;
}

.tournament-hero__eyebrow {
  margin: 0 0 0.25rem;
  color: rgb(220 239 235 / 78%);
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.1em;
}

.tournament-hero__header h2 {
  margin: 0;
  font-size: clamp(1.35rem, 2.5vw, 1.65rem);
}

.tournament-stage {
  position: relative;
  display: grid;
  justify-items: center;
  gap: 0.65rem;
  padding: 0.5rem 0;
  text-align: center;
}

.tournament-glow {
  position: absolute;
  top: 44%;
  left: 50%;
  width: 8.5rem;
  height: 8.5rem;
  border-radius: 999px;
  background: radial-gradient(circle, rgb(132 208 192 / 26%) 0%, transparent 72%);
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.tournament-emblem {
  position: relative;
  display: grid;
  place-items: center;
  width: 6rem;
  height: 6rem;
  border: 1px solid rgb(255 255 255 / 20%);
  border-radius: 999px;
  background: rgb(255 255 255 / 10%);
}

.emblem-medal {
  font-size: 2.75rem;
  line-height: 1;
}

.tournament-stage__status {
  margin: 0;
  color: rgb(237 244 242 / 90%);
  font-size: 0.88rem;
  font-weight: 600;
}

.tournament-summary-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.5rem;
  margin: 0;
  padding-top: 0.9rem;
  border-top: 1px solid rgb(255 255 255 / 16%);
  text-align: center;
}

.tournament-summary-grid dt {
  color: rgb(220 239 235 / 72%);
  font-size: 0.72rem;
}

.tournament-summary-grid dd {
  margin: 0.15rem 0 0;
  font-size: 0.95rem;
  font-weight: 700;
}

.tournament-panel {
  display: grid;
  gap: 1rem;
  align-content: start;
  padding: clamp(1.15rem, 3vw, 1.65rem);
}

.config-group {
  display: grid;
  gap: 0.75rem;
}

.config-group h3 {
  margin: 0;
  font-size: 0.95rem;
  font-weight: 750;
}

.running-meta {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.9rem;
}

.action-button {
  width: 100%;
  min-height: 2.85rem;
}

.round-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.6rem;
}

.round-card {
  display: grid;
  gap: 0.25rem;
  padding: 0.7rem 0.8rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  font-size: 0.85rem;
}

.round-card.is-done {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
}

.round-card span {
  color: var(--color-ink-muted);
}

.round-card b {
  color: var(--color-accent);
}

.medal-result {
  display: flex;
  align-items: center;
  gap: 0.9rem;
  padding: 0.85rem 1rem;
  border: 1px solid var(--color-accent);
  border-radius: var(--radius-md);
  background: var(--color-accent-soft);
}

.medal-icon {
  font-size: 2.4rem;
  line-height: 1;
}

.medal-result h3 {
  margin: 0;
}

.medal-result p {
  margin: 0.2rem 0 0;
  color: var(--color-ink-muted);
  font-size: 0.88rem;
}

.score-rules {
  padding-top: 0.5rem;
  border-top: 1px solid var(--color-line);
  color: var(--color-ink-muted);
  font-size: 0.85rem;
}

.score-rules summary {
  cursor: pointer;
  font-weight: 600;
}

.score-rules p {
  margin: 0.5rem 0 0;
  line-height: 1.45;
}

@media (max-width: 760px) {
  .tournament-shell {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 560px) {
  .round-grid {
    grid-template-columns: 1fr;
  }
}
</style>
