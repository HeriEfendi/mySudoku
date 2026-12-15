<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import FeatureShell from '../../../shared/ui/FeatureShell.vue'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import {
  CLASSIC_DIFFICULTY_OPTIONS,
  classicDifficultyLabel,
  warmSeededClassicPuzzles,
  type ClassicDifficulty,
} from '../../classic/api/classicGenerator'
import { loadContentProgress, saveContentProgress } from '../../../shared/api/contentProgress'
import { loadActiveGame } from '../../classic/api/gameStorage'
import {
  createTournamentProgress,
  DEFAULT_TOURNAMENT_ROUND_SECONDS,
  isValidTournamentProgress,
  nextTournamentRound,
  TOURNAMENT_PROGRESS_ID,
  TOURNAMENT_TIME_OPTIONS,
  tournamentMedal,
  tournamentTotal,
  type TournamentProgress,
} from '../api/tournament'

const router = useRouter()
const difficulty = ref<ClassicDifficulty>('easy')
const roundTimeSeconds = ref<number>(DEFAULT_TOURNAMENT_ROUND_SECONDS)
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
const activeRoundMinutes = computed(() =>
  Math.round(
    ((progress.value && nextRound.value !== null
      ? (progress.value.roundTimeSeconds ?? DEFAULT_TOURNAMENT_ROUND_SECONDS)
      : roundTimeSeconds.value) / 60),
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
    const run = createTournamentProgress(seed, difficulty.value, roundTimeSeconds.value)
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
  const timeLimit = run.roundTimeSeconds ?? DEFAULT_TOURNAMENT_ROUND_SECONDS
  await router.push({
    path: '/classic',
    query: {
      mode: 'timed',
      timeLimit: String(timeLimit),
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
    const active = await loadActiveGame('timed')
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
          mode: 'timed',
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
  <main class="page-stack">
    <StatusBanner
      v-if="error"
      kind="error"
      :message="error"
      action-label="Reset data turnamen"
      @action="resetTournament"
    />

    <FeatureShell
      eyebrow="TURNAMEN BERWAKTU · OFFLINE"
      title="Tiga Ronde Berbatas Waktu"
      aria-label="Turnamen Berwaktu"
      panel-aria-label="Pengaturan dan Progres Turnamen Berwaktu"
    >
      <template #hero>
        <div class="feature-stage">
          <div class="feature-glow" aria-hidden="true" />
          <div class="feature-emblem" aria-hidden="true">
            <span v-if="nextRound === null && progress" class="emblem-medal">
              {{ medal === 'gold' ? '🏅' : medal === 'silver' ? '🥈' : medal === 'bronze' ? '🥉' : '◇' }}
            </span>
            <span v-else class="emblem-medal">♜</span>
          </div>
          <p class="tournament-status">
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
      </template>

      <template #hero-footer>
        <dl class="feature-summary-grid">
          <div>
            <dt>Kesulitan</dt>
            <dd>{{ activeDifficultyLabel }} · {{ activeRoundMinutes }}m</dd>
          </div>
          <div>
            <dt>Total Skor</dt>
            <dd>{{ total }} / 4500</dd>
          </div>
        </dl>
      </template>

      <div v-if="!progress || nextRound === null" class="feature-config-group">
        <h3>Batas Waktu per Ronde</h3>
        <div class="choice-grid" role="radiogroup" aria-label="Batas waktu per ronde">
          <button
            v-for="option in TOURNAMENT_TIME_OPTIONS"
            :key="option.seconds"
            type="button"
            role="radio"
            class="choice-option"
            :class="{ 'is-selected': roundTimeSeconds === option.seconds }"
            :aria-checked="roundTimeSeconds === option.seconds"
            @click="roundTimeSeconds = option.seconds"
          >
            <span class="choice-label">{{ option.label }}</span>
            <small class="choice-hint">{{ option.hint }}</small>
          </button>
        </div>

        <h3>Pilih Tingkat Turnamen</h3>
        <DifficultyPicker
          v-model="difficulty"
          :options="CLASSIC_DIFFICULTY_OPTIONS"
          aria-label="Tingkat Turnamen"
        />
        <button
          class="primary-button feature-panel__cta"
          type="button"
          :disabled="loading"
          @click="startNew"
        >
          {{ loading ? 'Menyiapkan…' : progress ? 'Mulai turnamen baru' : 'Mulai turnamen' }}
        </button>
      </div>

      <div v-else class="feature-config-group">
        <h3>Turnamen Berjalan</h3>
        <p class="running-meta">
          Ronde {{ nextRound }} dari 3 · Tingkat {{ activeDifficultyLabel }} · {{ activeRoundMinutes }} menit/ronde
        </p>
        <button class="primary-button feature-panel__cta" type="button" @click="continueRun">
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
    </FeatureShell>
  </main>
</template>

<style scoped>
.emblem-medal { font-size: 2.75rem; line-height: 1; }
.tournament-status { margin: 0; color: rgb(237 244 242 / 90%); font-size: 0.88rem; font-weight: 600; }
.running-meta { margin: 0; color: var(--color-ink-muted); font-size: 0.9rem; }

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

.round-card.is-done { border-color: var(--color-accent); background: var(--color-accent-soft); }
.round-card span { color: var(--color-ink-muted); }
.round-card b { color: var(--color-accent); }

.medal-result {
  display: flex;
  align-items: center;
  gap: 0.9rem;
  padding: 0.85rem 1rem;
  border: 1px solid var(--color-accent);
  border-radius: var(--radius-md);
  background: var(--color-accent-soft);
}

.medal-icon { font-size: 2.4rem; line-height: 1; }
.medal-result h3 { margin: 0; }
.medal-result p { margin: 0.2rem 0 0; color: var(--color-ink-muted); font-size: 0.88rem; }

.score-rules {
  padding-top: 0.5rem;
  border-top: 1px solid var(--color-line);
  color: var(--color-ink-muted);
  font-size: 0.85rem;
}

.score-rules summary { cursor: pointer; font-weight: 600; }
.score-rules p { margin: 0.5rem 0 0; line-height: 1.45; }

@media (max-width: 560px) {
  .round-grid { grid-template-columns: 1fr; }
}
</style>
