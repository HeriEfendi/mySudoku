<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { SNAPSHOT_SCHEMA_VERSION, saveActiveGame } from '../../classic/api/gameStorage'
import { CLASSIC_DEFAULT_MAX_ATTEMPTS, CLASSIC_DIFFICULTY_OPTIONS, startClassicGame, type ClassicDifficulty } from '../../classic/api/classicGenerator'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'

const router = useRouter()
const difficulty = ref<ClassicDifficulty>('easy')
const minutes = ref(5)
const busy = ref(false)
const error = ref('')

async function start() {
  if (!isTauri() || busy.value) return
  busy.value = true
  error.value = ''
  try {
    const generated = await startClassicGame(difficulty.value, CLASSIC_DEFAULT_MAX_ATTEMPTS, crypto.randomUUID())
    const limit = minutes.value * 60
    const snapshot: ActiveGameSnapshot = {
      schemaVersion: SNAPSHOT_SCHEMA_VERSION, mode: 'timed', puzzleId: generated.fingerprint, seed: generated.seed,
      generatorVersion: generated.generatorVersion, fingerprint: generated.fingerprint,
      difficulty: generated.difficulty, difficultyRating: generated.difficultyRating,
      highestTechnique: generated.highestTechnique, dailyDate: null, timeLimitSeconds: limit,
      remainingSeconds: limit, timedOut: false, puzzle: generated.puzzle, solution: generated.solution,
      killerCages: [],
      contentId: null, contentItemId: null, contentLevel: null,
      entries: generated.puzzle, notes: Array.from({ length: 81 }, () => []), elapsedSeconds: 0,
      hintsUsed: 0, mistakes: 0, completed: false, abandoned: false, undoStack: [], redoStack: [],
    }
    await saveActiveGame(snapshot)
    await router.push({ path: '/classic', query: { mode: 'timed' } })
  } catch (cause) { error.value = toAppIpcError(cause, 'Tantangan waktu gagal dimulai.').message }
  finally { busy.value = false }
}
</script>

<template>
  <section class="panel-card timed-card">
    <p class="eyebrow">TANTANGAN LOKAL · OFFLINE</p><h2>Tantangan Waktu</h2>
    <p>Pilih tingkat dan hitung mundur. Waktu tersimpan di perangkat.</p>
    <StatusBanner v-if="error" kind="error" :message="error" />
    <label>Kesulitan
      <DifficultyPicker v-model="difficulty" :options="CLASSIC_DIFFICULTY_OPTIONS" aria-label="Tingkat Tantangan Waktu" />
    </label>
    <fieldset><legend>Durasi</legend><label v-for="value in [5, 10, 15]" :key="value"><input v-model="minutes" type="radio" :value="value" /> {{ value }} menit</label></fieldset>
    <button class="primary-button" type="button" :disabled="busy" @click="start">{{ busy ? 'Menyiapkan…' : 'Mulai tantangan' }}</button>
  </section>
</template>

<style scoped>.timed-card { display: grid; gap: 1rem; padding: clamp(1rem, 3vw, 1.45rem); border: 1px solid var(--color-line); border-radius: var(--radius-lg); background: var(--color-surface); box-shadow: var(--shadow-card); } fieldset { display: flex; flex-wrap: wrap; gap: 1rem; border: 1px solid var(--color-line); border-radius: var(--radius-sm); } .primary-button { min-height: 2.8rem; padding: .55rem 1.15rem; border: 0; border-radius: var(--radius-sm); background: var(--color-accent); color: var(--color-accent-ink); font-weight: 700; }</style>
