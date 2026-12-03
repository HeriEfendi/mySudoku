<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, onBeforeUnmount, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { useClassicGame } from '../../classic/composables/useClassicGame'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import type { KillerCageDto } from '../api/KillerCageDto'
import { findKillerConflicts } from '../domain/killerConflicts'
import { generateKillerRatedPuzzle, type KillerDifficulty } from '../api/killerGenerator'
import { saveActiveGame } from '../../classic/api/gameStorage'
import { formatDuration } from '../../../shared/timer/formatDuration'
import SudokuBoard from '../../../shared/ui/SudokuBoard.vue'
import NumberPad from '../../../shared/ui/NumberPad.vue'
import GameTimer from '../../../shared/ui/GameTimer.vue'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import ActionToolbar from '../../../shared/ui/ActionToolbar.vue'
import GameResultDialog from '../../../shared/ui/GameResultDialog.vue'
import ConfirmDialog from '../../../shared/ui/ConfirmDialog.vue'

const router = useRouter()
const game = useClassicGame()
const difficulty = ref<KillerDifficulty>('easy')
const cages = ref<KillerCageDto[]>([])
const loading = ref(false)
const error = ref('')
const confirmReplace = ref(false)
const confirmSurrender = ref(false)
const options = [
  { value: 'easy', label: 'Mudah', hint: 'Single dasar' },
  { value: 'medium', label: 'Sedang', hint: 'Kombinasi kandang' },
  { value: 'hard', label: 'Sulit', hint: 'Deduksi lanjutan' },
  { value: 'expert', label: 'Ahli', hint: 'Teknik tingkat tinggi' },
]
const conflicts = computed(() => [...new Set([...game.conflictingIndices.value, ...findKillerConflicts(game.entries.value, cages.value)])])
const result = computed<'win' | 'surrender' | 'timeout'>(() => game.activeSnapshot.value?.timedOut ? 'timeout' : game.activeSnapshot.value?.abandoned ? 'surrender' : game.entries.value.every((v, i) => v === game.activeSnapshot.value?.solution[i]) ? 'win' : 'surrender')

function persist() { game.persistSnapshot() }

async function createGame() {
  if (!isTauri() || loading.value) return
  loading.value = true
  error.value = ''
  try {
    const bytes = crypto.getRandomValues(new Uint32Array(2))
    const seed = ((BigInt(bytes[0]!) << 32n) | BigInt(bytes[1]!)).toString()
    const generated = await generateKillerRatedPuzzle(seed, difficulty.value, 200, crypto.randomUUID())
    const snapshot: ActiveGameSnapshot = {
      schemaVersion: 3, mode: 'killer', puzzleId: generated.fingerprint, seed: generated.seed,
      generatorVersion: generated.generatorVersion, fingerprint: generated.fingerprint,
      contentId: null, contentItemId: null, contentLevel: null,
      difficulty: generated.difficulty, difficultyRating: generated.difficultyRating,
      highestTechnique: generated.highestTechnique, dailyDate: null, timeLimitSeconds: null,
      remainingSeconds: null, timedOut: false, killerCages: generated.cages,
      puzzle: generated.puzzle, solution: generated.solution, entries: [...generated.puzzle],
      notes: Array.from({ length: 81 }, () => []), elapsedSeconds: 0, hintsUsed: 0,
      completed: false, abandoned: false, undoStack: [], redoStack: [],
    }
    await saveActiveGame(snapshot)
    cages.value = generated.cages
    game.hydrateSnapshot(snapshot)
    await router.replace('/killer')
  } catch (cause) { error.value = toAppIpcError(cause, 'Generator Killer gagal membuat puzzle.').message }
  finally { loading.value = false }
}

async function restore() {
  await game.restoreActiveGame('killer')
  cages.value = game.activeSnapshot.value?.killerCages ?? []
  if (game.activeSnapshot.value) difficulty.value = game.activeSnapshot.value.difficulty as KillerDifficulty
  if (!game.hasActiveGame.value && isTauri()) await createGame()
}

function surrender() {
  confirmSurrender.value = false
  if (!game.activeSnapshot.value) return
  game.completed.value = true
  game.activeSnapshot.value.completed = true
  game.activeSnapshot.value.abandoned = true
  persist()
}

function handleKeydown(event: KeyboardEvent) {
  const target = event.target as HTMLElement | null
  if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) return
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') {
    event.preventDefault()
    if (event.shiftKey) void game.redo()
    else void game.undo()
    return
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'y') { event.preventDefault(); void game.redo(); return }
  if (/^[1-9]$/.test(event.key)) { event.preventDefault(); void game.inputDigit(Number(event.key)); return }
  if (event.key === 'Backspace' || event.key === 'Delete') { event.preventDefault(); void game.eraseSelectedCell() }
  if (event.key.toLowerCase() === 'n') game.toggleNotesMode()
}

onMounted(() => { window.addEventListener('keydown', handleKeydown); void restore() })
onBeforeUnmount(() => { window.removeEventListener('keydown', handleKeydown); persist() })
</script>

<template>
  <main class="killer-page">
    <header class="killer-header"><span class="mode-pill">Killer Sudoku</span><strong>{{ difficulty.toUpperCase() }}</strong><GameTimer :seconds="game.elapsedSeconds.value" :paused="game.isPausedByLifecycle.value" /></header>
    <StatusBanner v-if="error || game.errorMessage.value" kind="error" :message="error || game.errorMessage.value" />
    <p v-if="game.statusMessage.value" class="status-line">{{ game.statusMessage.value }}</p>
    <section class="killer-layout">
      <div class="board-column">
        <SudokuBoard :grid="game.entries.value" :initial-grid="game.initialGrid.value" :notes="game.notes.value" :selected-index="game.selectedIndex.value" :active-digit="game.activeDigit.value" :conflicting-indices="conflicts" :cages="cages" :disabled="!game.hasActiveGame.value || game.completed.value || loading" @select="game.selectCell" />
        <ActionToolbar :can-undo="game.canUndo.value" :can-redo="game.canRedo.value" :can-erase="game.canErase.value" :notes-mode="game.notesMode.value" :can-hint="false" :disabled="game.completed.value || loading" @undo="game.undo" @redo="game.redo" @erase="game.eraseSelectedCell" @toggle-notes="game.toggleNotesMode" />
        <NumberPad :counts="game.digitCounts.value" :active-digit="game.activeDigit.value" :disabled="game.completed.value || loading" @choose="game.inputDigit" />
      </div>
      <aside class="panel-card">
        <h2>Puzzle Killer Baru</h2><p>Setiap kandang memiliki target jumlah dan tidak boleh mengulang angka.</p>
        <DifficultyPicker v-model="difficulty" :options="options" aria-label="Pilih tingkat Killer" />
        <button class="primary-button" type="button" :disabled="loading" @click="game.isUnfinishedGame.value ? confirmReplace = true : createGame()">{{ loading ? 'Membuat puzzle…' : 'Mulai puzzle baru' }}</button>
        <button v-if="game.isUnfinishedGame.value" class="secondary-button" type="button" @click="confirmSurrender = true">Menyerah</button>
        <p v-if="game.activeSnapshot.value">{{ game.activeSnapshot.value.highestTechnique }} · {{ formatDuration(game.elapsedSeconds.value) }}</p>
      </aside>
    </section>
    <ConfirmDialog :open="confirmReplace" title="Ganti puzzle Killer?" message="Progres yang belum selesai akan diganti dengan puzzle baru." confirm-label="Mulai baru" cancel-label="Lanjut" :danger="true" @confirm="confirmReplace = false; void createGame()" @cancel="confirmReplace = false" />
    <ConfirmDialog :open="confirmSurrender" title="Menyerah dari Killer?" message="Permainan akan dihentikan dan tidak dihitung sebagai kemenangan." icon="🏳️" confirm-label="Menyerah" cancel-label="Lanjut" :danger="true" @confirm="surrender" @cancel="confirmSurrender = false" />
    <GameResultDialog :open="game.completed.value" :result="result" :time="formatDuration(game.elapsedSeconds.value)" :hints="game.hintsUsed.value" @new-game="createGame" @dismiss="() => undefined" />
  </main>
</template>

<style scoped>
.killer-page { display: grid; gap: 1rem; }
.killer-header { display: flex; align-items: center; gap: .75rem; }
.killer-layout { display: grid; grid-template-columns: minmax(0,1.2fr) minmax(16rem,.8fr); gap: 1rem; align-items: start; }
.board-column,.panel-card { display: grid; gap: .8rem; }
.board-column { justify-items: center; padding: 1rem; background: var(--color-surface); border: 1px solid var(--color-line); border-radius: var(--radius-lg); }
.panel-card { padding: 1rem; background: var(--color-surface); border: 1px solid var(--color-line); border-radius: var(--radius-lg); }
.mode-pill { border-radius: 99px; padding: .3rem .7rem; background: var(--color-accent-soft); color: var(--color-accent); }
@media (max-width: 760px) { .killer-layout { grid-template-columns: 1fr; } }
</style>
