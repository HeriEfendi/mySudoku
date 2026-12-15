<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import FeatureShell from '../../../shared/ui/FeatureShell.vue'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { SNAPSHOT_SCHEMA_VERSION, saveActiveGame } from '../../classic/api/gameStorage'
import {
  CLASSIC_DEFAULT_MAX_ATTEMPTS,
  CLASSIC_DIFFICULTY_OPTIONS,
  classicDifficultyLabel,
  startClassicGame,
  type ClassicDifficulty,
} from '../../classic/api/classicGenerator'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'

const DURATION_OPTIONS = [
  { minutes: 5, label: '5 Menit', hint: 'Cepat' },
  { minutes: 10, label: '10 Menit', hint: 'Standar' },
  { minutes: 15, label: '15 Menit', hint: 'Santai' },
] as const

const router = useRouter()
const difficulty = ref<ClassicDifficulty>('easy')
const minutes = ref(5)
const busy = ref(false)
const error = ref('')

const formattedCountdown = computed(() => `${String(minutes.value).padStart(2, '0')}:00`)
const difficultyLabel = computed(() => classicDifficultyLabel(difficulty.value))
const progressArcOffset = computed(() => {
  const circumference = 2 * Math.PI * 52
  const fraction = minutes.value / 15
  return circumference * (1 - fraction)
})

async function start() {
  if (!isTauri() || busy.value) return
  busy.value = true
  error.value = ''
  try {
    const generated = await startClassicGame(
      difficulty.value,
      CLASSIC_DEFAULT_MAX_ATTEMPTS,
      crypto.randomUUID(),
    )
    const limit = minutes.value * 60
    const snapshot: ActiveGameSnapshot = {
      schemaVersion: SNAPSHOT_SCHEMA_VERSION,
      mode: 'timed',
      puzzleId: generated.fingerprint,
      seed: generated.seed,
      generatorVersion: generated.generatorVersion,
      fingerprint: generated.fingerprint,
      difficulty: generated.difficulty,
      difficultyRating: generated.difficultyRating,
      highestTechnique: generated.highestTechnique,
      dailyDate: null,
      timeLimitSeconds: limit,
      remainingSeconds: limit,
      timedOut: false,
      puzzle: generated.puzzle,
      solution: generated.solution,
      killerCages: [],
      contentId: null,
      contentItemId: null,
      contentLevel: null,
      entries: generated.puzzle,
      notes: Array.from({ length: 81 }, () => []),
      elapsedSeconds: 0,
      hintsUsed: 0,
      mistakes: 0,
      completed: false,
      abandoned: false,
      undoStack: [],
      redoStack: [],
    }
    await saveActiveGame(snapshot)
    await router.push({ path: '/classic', query: { mode: 'timed' } })
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Tantangan waktu gagal dimulai.').message
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <main class="page-stack">
    <StatusBanner v-if="error" kind="error" :message="error" />

    <FeatureShell
      eyebrow="TANTANGAN WAKTU · OFFLINE"
      title="Tantangan Waktu"
      panel-aria-label="Pengaturan Tantangan Waktu"
    >
      <template #hero>
        <div class="feature-stage">
          <div class="feature-glow" aria-hidden="true" />
          <svg
            class="timer-svg"
            viewBox="0 0 140 152"
            fill="none"
            role="img"
            :aria-label="`Stopwatch ${minutes} menit`"
          >
            <defs>
              <linearGradient id="timerRing" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stop-color="#84d0c0" />
                <stop offset="100%" stop-color="#fbbf24" />
              </linearGradient>
            </defs>

            <rect x="60" y="6" width="20" height="8" rx="3" fill="rgba(255,255,255,0.45)" />
            <rect x="66" y="14" width="8" height="8" fill="rgba(255,255,255,0.35)" />
            <path
              d="M108 32 L117 24"
              stroke="rgba(255,255,255,0.45)"
              stroke-width="6"
              stroke-linecap="round"
            />
            <circle
              cx="70"
              cy="84"
              r="52"
              fill="rgba(255,255,255,0.08)"
              stroke="rgba(255,255,255,0.18)"
              stroke-width="8"
            />
            <circle
              cx="70"
              cy="84"
              r="52"
              stroke="url(#timerRing)"
              stroke-width="8"
              stroke-linecap="round"
              :stroke-dasharray="2 * Math.PI * 52"
              :stroke-dashoffset="progressArcOffset"
              transform="rotate(-90 70 84)"
            />
            <text
              x="70"
              y="91"
              text-anchor="middle"
              fill="#f3faf8"
              font-size="24"
              font-weight="750"
              font-variant-numeric="tabular-nums"
            >
              {{ formattedCountdown }}
            </text>
          </svg>
        </div>
      </template>

      <template #hero-footer>
        <dl class="feature-summary-grid timed-summary-grid">
          <div>
            <dt>Kesulitan</dt>
            <dd>{{ difficultyLabel }}</dd>
          </div>
          <div>
            <dt>Durasi</dt>
            <dd>{{ minutes }} menit</dd>
          </div>
        </dl>
      </template>

      <div class="feature-config-group">
        <h3>Tingkat Kesulitan</h3>
        <DifficultyPicker
          v-model="difficulty"
          :options="CLASSIC_DIFFICULTY_OPTIONS"
          :disabled="busy"
          aria-label="Tingkat Tantangan Waktu"
        />
      </div>

      <div class="feature-config-group">
        <h3>Durasi Hitung Mundur</h3>
        <div class="choice-grid" role="radiogroup" aria-label="Durasi Tantangan Waktu">
          <button
            v-for="option in DURATION_OPTIONS"
            :key="option.minutes"
            type="button"
            role="radio"
            class="choice-option duration-option"
            :class="{ 'is-selected': minutes === option.minutes }"
            :aria-checked="minutes === option.minutes"
            :disabled="busy"
            @click="minutes = option.minutes"
          >
            <span class="choice-label">{{ option.label }}</span>
            <small class="choice-hint">{{ option.hint }}</small>
          </button>
        </div>
      </div>

      <footer class="feature-panel__footer">
        <p class="feature-panel__meta">
          <strong>{{ difficultyLabel }}</strong>
          <span aria-hidden="true"> · </span>
          <span>Batas waktu {{ minutes }} menit</span>
        </p>

        <button
          class="primary-button feature-panel__cta start-button"
          type="button"
          :disabled="busy"
          @click="start"
        >
          {{ busy ? 'Menyiapkan…' : 'Mulai tantangan' }}
        </button>
      </footer>
    </FeatureShell>
  </main>
</template>

<style scoped>
.timer-svg {
  position: relative;
  width: 9rem;
  height: 9.8rem;
  filter: drop-shadow(0 8px 18px rgb(0 0 0 / 28%));
}
</style>
