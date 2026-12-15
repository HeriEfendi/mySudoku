<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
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
  <main class="timed-page">
    <StatusBanner v-if="error" kind="error" :message="error" />

    <section class="timed-shell" aria-label="Tantangan Waktu">
      <aside class="timed-hero" aria-label="Ringkasan Tantangan Waktu">
        <div class="timed-hero__header">
          <p class="timed-hero__eyebrow">TANTANGAN WAKTU · OFFLINE</p>
          <h2>Tantangan Waktu</h2>
        </div>

        <div class="timer-stage">
          <div class="timer-glow" aria-hidden="true" />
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

            <!-- Tombol atas stopwatch -->
            <rect x="60" y="6" width="20" height="8" rx="3" fill="rgba(255,255,255,0.45)" />
            <rect x="66" y="14" width="8" height="8" fill="rgba(255,255,255,0.35)" />
            <path
              d="M108 32 L117 24"
              stroke="rgba(255,255,255,0.45)"
              stroke-width="6"
              stroke-linecap="round"
            />

            <!-- Lingkaran dasar -->
            <circle
              cx="70"
              cy="84"
              r="52"
              fill="rgba(255,255,255,0.08)"
              stroke="rgba(255,255,255,0.18)"
              stroke-width="8"
            />

            <!-- Lingkaran progres durasi -->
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

        <dl class="timed-summary-grid">
          <div>
            <dt>Kesulitan</dt>
            <dd>{{ difficultyLabel }}</dd>
          </div>
          <div>
            <dt>Durasi</dt>
            <dd>{{ minutes }} menit</dd>
          </div>
        </dl>
      </aside>

      <section class="timed-config" aria-label="Pengaturan Tantangan Waktu">
        <div class="config-group">
          <h3>Tingkat Kesulitan</h3>
          <DifficultyPicker
            v-model="difficulty"
            :options="CLASSIC_DIFFICULTY_OPTIONS"
            :disabled="busy"
            aria-label="Tingkat Tantangan Waktu"
          />
        </div>

        <div class="config-group">
          <h3>Durasi Hitung Mundur</h3>
          <div class="duration-grid" role="radiogroup" aria-label="Durasi Tantangan Waktu">
            <button
              v-for="option in DURATION_OPTIONS"
              :key="option.minutes"
              type="button"
              role="radio"
              class="duration-option"
              :class="{ 'is-selected': minutes === option.minutes }"
              :aria-checked="minutes === option.minutes"
              :disabled="busy"
              @click="minutes = option.minutes"
            >
              <span class="duration-label">{{ option.label }}</span>
              <small class="duration-hint">{{ option.hint }}</small>
            </button>
          </div>
        </div>

        <footer class="timed-footer">
          <p class="timed-meta">
            <strong>{{ difficultyLabel }}</strong>
            <span aria-hidden="true"> · </span>
            <span>Batas waktu {{ minutes }} menit</span>
          </p>

          <button class="primary-button start-button" type="button" :disabled="busy" @click="start">
            {{ busy ? 'Menyiapkan…' : 'Mulai tantangan' }}
          </button>
        </footer>
      </section>
    </section>
  </main>
</template>

<style scoped>
.timed-page {
  display: grid;
  gap: 1rem;
}

.timed-shell {
  display: grid;
  grid-template-columns: minmax(16rem, 0.95fr) minmax(20rem, 1.35fr);
  overflow: hidden;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.timed-hero {
  position: relative;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1.25rem;
  padding: clamp(1.25rem, 3vw, 1.75rem);
  background: linear-gradient(155deg, #165f5a 0%, #0f3f45 60%, #132c33 100%);
  color: #f3faf8;
}

.timed-hero__eyebrow {
  margin: 0 0 0.25rem;
  color: rgb(220 239 235 / 78%);
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.1em;
}

.timed-hero__header h2 {
  margin: 0;
  font-size: clamp(1.35rem, 2.5vw, 1.65rem);
}

.timer-stage {
  position: relative;
  display: grid;
  justify-items: center;
  padding: 0.5rem 0;
}

.timer-glow {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 9.5rem;
  height: 9.5rem;
  border-radius: 999px;
  background: radial-gradient(circle, rgb(132 208 192 / 28%) 0%, transparent 72%);
  transform: translate(-50%, -48%);
  pointer-events: none;
}

.timer-svg {
  position: relative;
  width: 9rem;
  height: 9.8rem;
  filter: drop-shadow(0 8px 18px rgb(0 0 0 / 28%));
}

.timed-summary-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.5rem;
  margin: 0;
  padding-top: 0.9rem;
  border-top: 1px solid rgb(255 255 255 / 16%);
  text-align: center;
}

.timed-summary-grid dt {
  color: rgb(220 239 235 / 72%);
  font-size: 0.72rem;
}

.timed-summary-grid dd {
  margin: 0.15rem 0 0;
  font-size: 0.95rem;
  font-weight: 700;
}

.timed-config {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1.25rem;
  padding: clamp(1.15rem, 3vw, 1.65rem);
}

.config-group {
  display: grid;
  gap: 0.6rem;
}

.config-group h3 {
  margin: 0;
  color: var(--color-ink);
  font-size: 0.95rem;
  font-weight: 750;
}

.duration-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.5rem;
}

.duration-option {
  display: grid;
  min-height: 2.85rem;
  gap: 0.15rem;
  padding: 0.55rem 0.75rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-surface);
  color: var(--color-ink);
  text-align: left;
  transition: background-color 0.15s ease, border-color 0.15s ease;
}

.duration-option:hover:not(:disabled):not(.is-selected) {
  background: var(--color-surface-muted);
}

.duration-option.is-selected {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
}

.duration-label {
  font-size: 0.9rem;
  font-weight: 700;
}

.duration-hint {
  color: var(--color-ink-muted);
  font-size: 0.75rem;
}

.timed-footer {
  display: grid;
  gap: 0.75rem;
  padding-top: 0.5rem;
  border-top: 1px solid var(--color-line);
}

.timed-meta {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.86rem;
  text-align: center;
}

.timed-meta strong {
  color: var(--color-ink);
}

.start-button {
  width: 100%;
  min-height: 2.85rem;
}

@media (max-width: 760px) {
  .timed-shell {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 480px) {
  .duration-grid {
    grid-template-columns: 1fr;
  }
}
</style>
