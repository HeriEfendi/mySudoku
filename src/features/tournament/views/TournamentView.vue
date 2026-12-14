<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import { CLASSIC_DIFFICULTY_OPTIONS, warmSeededClassicPuzzles, type ClassicDifficulty } from '../../classic/api/classicGenerator'
import { loadContentProgress, saveContentProgress } from '../../collections/api/contentProgress'
import { loadActiveGame } from '../../classic/api/gameStorage'
import { createTournamentProgress, isValidTournamentProgress, nextTournamentRound, TOURNAMENT_PROGRESS_ID, tournamentMedal, tournamentTotal, type TournamentProgress } from '../api/tournament'

const router = useRouter()
const difficulty = ref<ClassicDifficulty>('easy')
const progress = ref<TournamentProgress | null>(null)
const error = ref('')
const loading = ref(false)
const total = computed(() => progress.value ? tournamentTotal(progress.value) : 0)
const nextRound = computed(() => progress.value ? nextTournamentRound(progress.value) : null)
const medal = computed(() => progress.value && nextRound.value === null ? tournamentMedal(total.value) : null)

async function persist(next: TournamentProgress) {
  await saveContentProgress(TOURNAMENT_PROGRESS_ID, next)
  progress.value = next
}

async function load() {
  if (!isTauri()) return
  try {
    const stored = await loadContentProgress<TournamentProgress | null>(TOURNAMENT_PROGRESS_ID, null)
    if (stored && !isValidTournamentProgress(stored)) throw new Error('Data turnamen lokal rusak atau tidak didukung.')
    if (stored) {
      progress.value = stored
      const round = nextTournamentRound(stored)
      const roundSeed = round !== null ? stored.roundSeeds[round - 1] : undefined
      if (roundSeed) {
        void warmSeededClassicPuzzles([{ difficulty: stored.difficulty, seed: roundSeed }]).catch(() => undefined)
      }
    }
  } catch (cause) { error.value = toAppIpcError(cause, 'Turnamen lokal gagal dimuat.').message }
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
    const remainingTargets = run.roundSeeds.slice(1).map((roundSeed) => ({ difficulty: run.difficulty, seed: roundSeed }))
    void warmSeededClassicPuzzles(remainingTargets).catch(() => undefined)
    await openRound(run, 1)
  } catch (cause) { error.value = toAppIpcError(cause, 'Turnamen gagal dimulai.').message }
  finally { loading.value = false }
}

async function openRound(run: TournamentProgress, round: number) {
  const seed = run.roundSeeds[round - 1]
  if (!seed) return
  await router.push({ path: '/classic', query: {
    start: '1', difficulty: run.difficulty, seed,
    contentId: TOURNAMENT_PROGRESS_ID, contentItemId: run.runId, contentLevel: String(round),
  } })
}

async function continueRun() {
  const run = progress.value
  const round = nextRound.value
  if (!run || round === null) return
  try {
    const active = await loadActiveGame('classic')
    if (active && !active.completed && active.contentId === TOURNAMENT_PROGRESS_ID && active.contentItemId === run.runId && active.contentLevel === round) {
      await router.push({ path: '/classic', query: { contentId: TOURNAMENT_PROGRESS_ID, contentItemId: run.runId, contentLevel: String(round) } })
      return
    }
    await openRound(run, round)
  } catch (cause) { error.value = toAppIpcError(cause, 'Ronde turnamen gagal dipulihkan.').message }
}

async function resetTournament() {
  try {
    await saveContentProgress(TOURNAMENT_PROGRESS_ID, null)
    progress.value = null
    error.value = ''
  } catch (cause) { error.value = toAppIpcError(cause, 'Progres turnamen gagal direset.').message }
}

onMounted(load)
</script>

<template>
  <main class="tournament-page">
    <StatusBanner v-if="error" kind="error" :message="error" action-label="Reset data turnamen" @action="resetTournament" />
    <section class="tournament-hero">
      <p class="eyebrow">TURNAMEN LOKAL · OFFLINE</p>
      <h2>Tiga ronde, satu skor akhir</h2>
      <p>Pilih satu tingkat; seluruh ronde memakai tingkat itu. Hasil dan medali tersimpan hanya di perangkat ini.</p>
      <template v-if="!progress || nextRound === null">
        <DifficultyPicker v-model="difficulty" :options="CLASSIC_DIFFICULTY_OPTIONS" aria-label="Tingkat Turnamen" />
        <button class="primary-button" type="button" :disabled="loading" @click="startNew">{{ loading ? 'Menyiapkan…' : progress ? 'Mulai turnamen baru' : 'Mulai turnamen' }}</button>
      </template>
      <template v-else>
        <p>Turnamen berjalan · Ronde {{ nextRound }} dari 3 · {{ difficulty }}</p>
        <button class="primary-button" type="button" @click="continueRun">Lanjutkan ronde {{ nextRound }}</button>
      </template>
    </section>
    <section v-if="progress" class="round-grid" aria-label="Hasil ronde">
      <article v-for="(result, index) in progress.results" :key="index" class="round-card">
        <strong>Ronde {{ index + 1 }}</strong>
        <template v-if="result"><span>{{ result.solved ? 'Selesai' : 'Tidak selesai' }}</span><b>{{ result.score }} poin</b></template>
        <span v-else>Belum dimainkan</span>
      </article>
    </section>
    <section v-if="nextRound === null && progress" class="medal-result" aria-live="polite">
      <span class="medal-icon" aria-hidden="true">{{ medal === 'gold' ? '🏅' : medal === 'silver' ? '🥈' : medal === 'bronze' ? '🥉' : '◇' }}</span>
      <h2>{{ medal ? `Medali ${medal === 'gold' ? 'Emas' : medal === 'silver' ? 'Perak' : 'Perunggu'}` : 'Turnamen selesai' }}</h2>
      <p>Total skor: <strong>{{ total }} / 4500</strong></p>
    </section>
    <details class="score-rules"><summary>Aturan skor dan medali</summary><p>Ronde selesai: 1.000 poin + bonus waktu maksimal 500 (berkurang 1 tiap 30 detik) − 100 poin per petunjuk. Ronde tidak selesai bernilai 0. Bronze mulai 1.800, Silver 3.000, Gold 4.200 poin.</p></details>
  </main>
</template>

<style scoped>
.tournament-page { display: grid; gap: 1rem; }
.tournament-hero,.round-card,.medal-result,.score-rules { padding: 1rem; border: 1px solid var(--color-line); border-radius: var(--radius-lg); background: var(--color-surface); box-shadow: var(--shadow-card); }
.tournament-hero { display: grid; gap: .65rem; }
.tournament-hero h2,.medal-result h2 { margin: 0; }
.tournament-hero p { margin: 0; color: var(--color-ink-muted); }
.round-grid { display: grid; grid-template-columns: repeat(3,minmax(0,1fr)); gap: .7rem; }
.round-card { display: grid; gap: .4rem; }
.round-card b { color: var(--color-accent); }
.medal-result { display: grid; justify-items: center; gap: .45rem; background: var(--color-accent-soft); }
.medal-icon { font-size: 3rem; }
.score-rules { color: var(--color-ink-muted); }
@media (max-width: 560px) { .round-grid { grid-template-columns: 1fr; } }
</style>
