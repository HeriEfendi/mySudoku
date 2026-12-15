<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { useClassicGame } from '../../classic/composables/useClassicGame'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import { cancelGeneration, classicDifficultyLabel } from '../../classic/api/classicGenerator'
import type { KillerCageDto } from '../api/KillerCageDto'
import { findKillerConflicts } from '../domain/killerConflicts'
import { startKillerGame, type KillerDifficulty } from '../api/killerGenerator'
import { SNAPSHOT_SCHEMA_VERSION, loadActiveGame, saveActiveGame } from '../../classic/api/gameStorage'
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
const savedSnapshot = ref<ActiveGameSnapshot | null>(null)
const difficulty = ref<KillerDifficulty>('easy')
const cages = ref<KillerCageDto[]>([])
const loading = ref(false)
const isCancelling = ref(false)
const error = ref('')
const confirmReplace = ref(false)
const confirmSurrender = ref(false)
const showHintConfirm = ref(false)
const resultDismissed = ref(false)
let generationRequestId: string | null = null
const options = [
  { value: 'easy', label: 'Mudah', hint: 'Single dasar' },
  { value: 'medium', label: 'Sedang', hint: 'Kombinasi kandang' },
  { value: 'hard', label: 'Sulit', hint: 'Deduksi lanjutan' },
  { value: 'expert', label: 'Ahli', hint: 'Teknik tingkat tinggi' },
]
const killerConflicts = computed(() => findKillerConflicts(game.entries.value, cages.value))
const conflicts = computed(() => [...new Set([...game.conflictingIndices.value, ...killerConflicts.value])])
const hasUnfinishedSaved = computed(() => savedSnapshot.value !== null && !savedSnapshot.value.completed)
const savedFilledCount = computed(() =>
  savedSnapshot.value ? savedSnapshot.value.entries.filter((value) => value !== 0).length : 0,
)
const statusText = computed(() => {
  if (game.statusMessage.value) return game.statusMessage.value
  if (killerConflicts.value.length > 0) {
    return 'Ada konflik pada kandang Killer atau aturan baris, kolom, dan kotak 3×3.'
  }
  return ''
})
const result = computed<'win' | 'surrender' | 'timeout' | 'mistakes'>(() =>
  game.activeSnapshot.value?.timedOut
    ? 'timeout'
    : (game.activeSnapshot.value?.mistakes ?? 0) >= 3
      ? 'mistakes'
      : game.activeSnapshot.value?.abandoned
      ? 'surrender'
      : game.entries.value.every((v, i) => v === game.activeSnapshot.value?.solution[i])
        ? 'win'
        : 'surrender',
)

function persist() {
  if (game.hasActiveGame.value) {
    game.persistSnapshot()
  }
}

async function createGame() {
  if (!isTauri() || loading.value) return
  loading.value = true
  isCancelling.value = false
  error.value = ''
  resultDismissed.value = false
  const requestId = crypto.randomUUID()
  generationRequestId = requestId
  try {
    const generated = await startKillerGame(difficulty.value, 200, requestId)
    const snapshot: ActiveGameSnapshot = {
      schemaVersion: SNAPSHOT_SCHEMA_VERSION,
      mode: 'killer',
      puzzleId: generated.fingerprint,
      seed: generated.seed,
      generatorVersion: generated.generatorVersion,
      fingerprint: generated.fingerprint,
      contentId: null,
      contentItemId: null,
      contentLevel: null,
      difficulty: generated.difficulty,
      difficultyRating: generated.difficultyRating,
      highestTechnique: generated.highestTechnique,
      dailyDate: null,
      timeLimitSeconds: null,
      remainingSeconds: null,
      timedOut: false,
      killerCages: generated.cages,
      puzzle: generated.puzzle,
      solution: generated.solution,
      entries: [...generated.puzzle],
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
    savedSnapshot.value = null
    cages.value = generated.cages
    game.hydrateSnapshot(snapshot)
    await router.replace('/killer')
  } catch (cause) {
    const appError = toAppIpcError(cause, 'Generator Killer gagal membuat puzzle.')
    if (appError.code === 'CANCELLED') {
      game.statusMessage.value = 'Pembuatan puzzle Killer dibatalkan.'
    } else {
      error.value = appError.message
    }
  } finally {
    loading.value = false
    isCancelling.value = false
    generationRequestId = null
  }
}

async function cancelCurrentGeneration() {
  if (!generationRequestId || isCancelling.value) return
  isCancelling.value = true
  try {
    const cancelled = await cancelGeneration(generationRequestId)
    if (!cancelled) isCancelling.value = false
  } catch (cause) {
    isCancelling.value = false
    error.value = toAppIpcError(cause, 'Permintaan pembatalan gagal dikirim.').message
  }
}

async function restore() {
  if (!isTauri()) return
  game.errorMessage.value = ''
  game.needsStorageReset.value = false
  try {
    const saved = await loadActiveGame('killer')
    if (saved && !saved.completed) {
      savedSnapshot.value = saved
      difficulty.value = saved.difficulty as KillerDifficulty
    }
  } catch (cause) {
    const appError = toAppIpcError(cause, 'Progres lokal gagal dipulihkan.')
    game.errorMessage.value = appError.message
    game.needsStorageReset.value =
      appError.code === 'STORAGE_CORRUPT_DATA' ||
      appError.code === 'STORAGE_UNSUPPORTED_SCHEMA'
  }
}

async function resumeSavedGame() {
  if (!savedSnapshot.value || loading.value) return
  await game.restoreActiveGame('killer')
  if (game.hasActiveGame.value) {
    cages.value = game.activeSnapshot.value?.killerCages ?? []
    difficulty.value = (game.activeSnapshot.value?.difficulty as KillerDifficulty) ?? difficulty.value
    savedSnapshot.value = null
    if (game.statusMessage.value === 'Permainan Killer sebelumnya dipulihkan.') {
      game.statusMessage.value = ''
    }
  }
}

function surrender() {
  confirmSurrender.value = false
  if (!game.activeSnapshot.value) return
  game.completed.value = true
  game.activeSnapshot.value.completed = true
  game.activeSnapshot.value.abandoned = true
  persist()
}

function requestHintWithConfirm() {
  if (!game.canHint.value || loading.value) return
  showHintConfirm.value = true
}

function confirmHint() {
  showHintConfirm.value = false
  void game.applyHint()
}

function handleKeydown(event: KeyboardEvent) {
  if (
    confirmReplace.value ||
    confirmSurrender.value ||
    showHintConfirm.value ||
    (game.completed.value && !resultDismissed.value)
  ) {
    return
  }
  const target = event.target as HTMLElement | null
  if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) return
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') {
    event.preventDefault()
    if (event.shiftKey) void game.redo()
    else void game.undo()
    return
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'y') { event.preventDefault(); void game.redo(); return }
  if (event.ctrlKey || event.metaKey || event.altKey) return
  if (/^[1-9]$/.test(event.key)) { event.preventDefault(); void game.inputDigit(Number(event.key)); return }
  if (event.key === 'Backspace' || event.key === 'Delete') { event.preventDefault(); void game.eraseSelectedCell(); return }
  if (event.key.toLowerCase() === 'n') { event.preventDefault(); game.toggleNotesMode() }
}

watch(() => game.completed.value, (completed) => {
  if (!completed) resultDismissed.value = false
})

onMounted(() => { window.addEventListener('keydown', handleKeydown); void restore() })
onBeforeUnmount(() => { window.removeEventListener('keydown', handleKeydown); persist() })
</script>

<template>
  <main class="killer-page">
    <header class="killer-header">
      <div class="mode-meta">
        <button type="button" class="exit-game-button" aria-label="Kembali ke Beranda" @click="router.push('/')">
          <span aria-hidden="true">←</span><span class="exit-label">Beranda</span>
        </button>
        <span class="mode-pill">Killer Sudoku</span>
        <strong v-if="game.hasActiveGame.value">{{ classicDifficultyLabel(game.activeSnapshot.value?.difficulty ?? difficulty) }}</strong>
      </div>
      <div v-if="game.hasActiveGame.value" class="meta-stats">
        <GameTimer :seconds="game.elapsedSeconds.value" :paused="game.isPausedByLifecycle.value" />
        <span class="hint-counter" :aria-label="`Petunjuk digunakan: ${game.hintsUsed.value}`">
          Petunjuk: <strong>{{ game.hintsUsed.value }}</strong>
        </span>
        <span class="mistake-counter" :class="{ 'is-critical': (game.activeSnapshot.value?.mistakes ?? 0) >= 2 }">
          Sisa <strong>{{ Math.max(0, 3 - (game.activeSnapshot.value?.mistakes ?? 0)) }}/3</strong>
        </span>
      </div>
    </header>
    <StatusBanner
      v-if="error || game.errorMessage.value"
      kind="error"
      :message="error || game.errorMessage.value"
      :action-label="
        game.needsStorageReset.value
          ? 'Hapus data rusak & mulai ulang'
          : !loading
            ? 'Coba lagi'
            : undefined
      "
      @action="game.needsStorageReset.value ? game.resetCorruptGame('killer') : createGame()"
    />
    <StatusBanner v-if="game.storageWarning.value" kind="error" :message="game.storageWarning.value" />
    <StatusBanner v-if="statusText" :kind="game.completed.value ? 'success' : 'info'" :message="statusText" />
    <section v-if="game.completed.value" class="completion-card" aria-label="Ringkasan selesai">
      <div>
        <h2>{{ result === 'win' ? 'Puzzle Killer selesai' : 'Permainan dihentikan' }}</h2>
        <p>Waktu: <strong>{{ formatDuration(game.elapsedSeconds.value) }}</strong> · Petunjuk: <strong>{{ game.hintsUsed.value }}</strong></p>
      </div>
      <button type="button" class="primary-button" @click="createGame">Main puzzle baru</button>
    </section>
    <section v-if="!game.hasActiveGame.value" class="killer-setup-shell" aria-label="Pengaturan Killer Sudoku">
      <aside class="killer-hero" aria-label="Ringkasan Killer Sudoku">
        <div class="killer-hero__header">
          <p class="killer-hero__eyebrow">KILLER SUDOKU · OFFLINE</p>
          <h2>Killer Sudoku</h2>
        </div>

        <div class="killer-stage">
          <div class="killer-glow" aria-hidden="true" />
          <svg class="killer-svg" viewBox="0 0 140 140" fill="none" role="img" aria-label="Ilustrasi kandang Killer Sudoku">
            <rect x="14" y="14" width="112" height="112" rx="14" fill="rgba(255,255,255,0.08)" stroke="rgba(255,255,255,0.28)" stroke-width="2" />
            <path d="M51 14 V126 M89 14 V126 M14 51 H126 M14 89 H126" stroke="rgba(255,255,255,0.16)" stroke-width="1.5" />
            <!-- Kandang 1 -->
            <rect x="19" y="19" width="65" height="27" rx="6" fill="rgba(132,208,192,0.22)" stroke="#84d0c0" stroke-width="2" stroke-dasharray="4 3" />
            <text x="24" y="31" fill="#fde68a" font-size="11" font-weight="800">12</text>
            <!-- Kandang 2 -->
            <path d="M94 19 H121 V84 H94 Z" fill="rgba(251,191,36,0.18)" stroke="#fbbf24" stroke-width="2" stroke-dasharray="4 3" />
            <text x="99" y="31" fill="#fde68a" font-size="11" font-weight="800">15</text>
            <!-- Kandang 3 -->
            <rect x="19" y="56" width="65" height="65" rx="6" fill="rgba(255,255,255,0.1)" stroke="rgba(255,255,255,0.55)" stroke-width="2" stroke-dasharray="4 3" />
            <text x="24" y="69" fill="#f3faf8" font-size="11" font-weight="800">21</text>
          </svg>
        </div>

        <dl class="killer-summary-grid">
          <div>
            <dt>Kandang</dt>
            <dd>Target jumlah</dd>
          </div>
          <div>
            <dt>Aturan</dt>
            <dd>Tanpa duplikat</dd>
          </div>
        </dl>
      </aside>

      <div class="killer-setup-panel">
        <div v-if="hasUnfinishedSaved && savedSnapshot" class="panel-card resume-card">
          <span class="resume-tag">Permainan aktif</span>
          <h2>Killer · {{ classicDifficultyLabel(savedSnapshot.difficulty) }}</h2>
          <p>
            {{ savedFilledCount }}/81 sel terisi · Waktu <strong>{{ formatDuration(savedSnapshot.elapsedSeconds) }}</strong>
            · Petunjuk {{ savedSnapshot.hintsUsed }} · Sisa {{ Math.max(0, 3 - (savedSnapshot.mistakes ?? 0)) }}/3
          </p>
          <button class="primary-button" type="button" :disabled="loading" @click="resumeSavedGame">
            Lanjutkan permainan
          </button>
        </div>

        <section class="panel-card setup-card">
          <div class="setup-card__header">
            <h3>Puzzle Killer Baru</h3>
            <p>Setiap kandang memiliki target jumlah dan tidak boleh mengulang angka.</p>
          </div>
          <DifficultyPicker v-model="difficulty" :options="options" :disabled="loading" aria-label="Pilih tingkat Killer" />
          <button class="primary-button" type="button" :disabled="loading" @click="(game.isUnfinishedGame.value || hasUnfinishedSaved) ? confirmReplace = true : createGame()">
            {{ loading ? 'Membuat puzzle…' : 'Mulai puzzle baru' }}
          </button>
          <button v-if="loading" class="secondary-button" type="button" :disabled="isCancelling" @click="cancelCurrentGeneration">
            {{ isCancelling ? 'Membatalkan…' : 'Batalkan generasi' }}
          </button>
        </section>
      </div>
    </section>

    <section v-else class="killer-layout">
      <div class="board-column">
        <SudokuBoard
          :grid="game.entries.value"
          :initial-grid="game.initialGrid.value"
          :notes="game.notes.value"
          :selected-index="game.selectedIndex.value"
          :active-digit="game.activeDigit.value"
          :conflicting-indices="conflicts"
          :wrong-indices="game.wrongIndices.value"
          :cages="cages"
          :disabled="!game.hasActiveGame.value || game.completed.value || loading"
          @select="game.selectCell"
        />
        <NumberPad
          :counts="game.digitCounts.value"
          :active-digit="game.activeDigit.value"
          :disabled="!game.hasActiveGame.value || game.completed.value || loading"
          @choose="game.inputDigit"
        />
        <ActionToolbar
          :can-undo="game.canUndo.value"
          :can-redo="game.canRedo.value"
          :can-erase="game.canErase.value"
          :notes-mode="game.notesMode.value"
          :can-hint="game.canHint.value"
          :can-surrender="game.isUnfinishedGame.value"
          :disabled="!game.hasActiveGame.value || game.completed.value || loading"
          @undo="game.undo"
          @redo="game.redo"
          @erase="game.eraseSelectedCell"
          @toggle-notes="game.toggleNotesMode"
          @hint="requestHintWithConfirm"
          @surrender="confirmSurrender = true"
        />
      </div>
      <aside v-if="game.completed.value" class="panel-card">
        <h2>Puzzle Killer Baru</h2>
        <p>Setiap kandang memiliki target jumlah dan tidak boleh mengulang angka.</p>
        <DifficultyPicker v-model="difficulty" :options="options" :disabled="loading" aria-label="Pilih tingkat Killer" />
        <button class="primary-button" type="button" :disabled="loading" @click="(game.isUnfinishedGame.value || hasUnfinishedSaved) ? confirmReplace = true : createGame()">
          {{ loading ? 'Membuat puzzle…' : 'Mulai puzzle baru' }}
        </button>
        <button v-if="loading" class="secondary-button" type="button" :disabled="isCancelling" @click="cancelCurrentGeneration">
          {{ isCancelling ? 'Membatalkan…' : 'Batalkan generasi' }}
        </button>
        <p v-if="game.activeSnapshot.value" class="meta-line">
          {{ game.activeSnapshot.value.highestTechnique }} · {{ formatDuration(game.elapsedSeconds.value) }}
        </p>
      </aside>
    </section>
    <ConfirmDialog
      :open="showHintConfirm"
      title="Gunakan petunjuk?"
      message="Satu sel kosong akan diisi dengan angka dari solusi dan penghitung petunjuk bertambah satu."
      confirm-label="Pakai petunjuk"
      cancel-label="Batal"
      @confirm="confirmHint"
      @cancel="showHintConfirm = false"
    />
    <ConfirmDialog :open="confirmReplace" title="Ganti puzzle Killer?" message="Progres yang belum selesai akan diganti dengan puzzle baru." confirm-label="Mulai baru" cancel-label="Lanjut" :danger="true" @confirm="confirmReplace = false; void createGame()" @cancel="confirmReplace = false" />
    <ConfirmDialog :open="confirmSurrender" title="Menyerah dari Killer?" message="Permainan akan dihentikan dan tidak dihitung sebagai kemenangan." icon="🏳️" confirm-label="Menyerah" cancel-label="Lanjut" :danger="true" @confirm="surrender" @cancel="confirmSurrender = false" />
    <GameResultDialog :open="game.completed.value && !resultDismissed" :result="result" :time="formatDuration(game.elapsedSeconds.value)" :hints="game.hintsUsed.value" @new-game="createGame" @dismiss="resultDismissed = true" />
  </main>
</template>

<style scoped>
.killer-page { display: grid; gap: .7rem; }
.killer-header { display: flex; flex-wrap: nowrap; align-items: center; justify-content: space-between; gap: .6rem; min-width: 0; }
.exit-game-button { display: inline-flex; min-height: 2rem; align-items: center; gap: .35rem; padding: .25rem .6rem; border: 1px solid var(--color-line); border-radius: 999px; background: var(--color-surface); color: var(--color-ink-muted); font-size: .8rem; font-weight: 650; }
.exit-game-button:hover { border-color: var(--color-accent); color: var(--color-accent); }
.mode-meta, .meta-stats { display: flex; flex-wrap: wrap; align-items: center; gap: .45rem; min-width: 0; }
.meta-stats { flex-wrap: nowrap; justify-content: flex-end; gap: .7rem; }
.meta-stats :deep(.game-timer) { gap: .3rem; padding: 0; border: 0; background: transparent; }
.meta-stats :deep(.timer-label) { font-size: .72rem; }
.meta-stats :deep(.timer-value) { font-size: .84rem; }
.hint-counter { padding: 0; color: var(--color-ink-muted); font-size: .78rem; white-space: nowrap; }
.hint-counter strong { color: var(--color-ink); }
.mistake-counter { color: var(--color-ink-muted); font-size: .76rem; white-space: nowrap; }
.mistake-counter strong { color: var(--color-ink); }
.mistake-counter.is-critical, .mistake-counter.is-critical strong { color: var(--color-danger); }
.completion-card { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 1rem; padding: 1rem 1.2rem; border: 1px solid var(--color-accent); border-radius: var(--radius-lg); background: var(--color-accent-soft); }
.completion-card h2 { margin: 0 0 .25rem; color: var(--color-accent); font-size: 1.15rem; }
.completion-card p { margin: 0; color: var(--color-ink); }
.killer-setup-shell { display: grid; grid-template-columns: minmax(16rem, 0.95fr) minmax(20rem, 1.35fr); overflow: hidden; border: 1px solid var(--color-line); border-radius: var(--radius-lg); background: var(--color-surface); box-shadow: var(--shadow-card); }
.killer-hero { display: flex; flex-direction: column; justify-content: space-between; gap: 1.25rem; padding: clamp(1.25rem, 3vw, 1.75rem); background: linear-gradient(155deg, #165f5a 0%, #0f3f45 60%, #132c33 100%); color: #f3faf8; }
.killer-hero__eyebrow { margin: 0 0 .25rem; color: rgb(220 239 235 / 78%); font-size: .7rem; font-weight: 700; letter-spacing: .1em; }
.killer-hero__header h2 { margin: 0; font-size: clamp(1.35rem, 2.5vw, 1.65rem); }
.killer-stage { position: relative; display: grid; justify-items: center; padding: .5rem 0; }
.killer-glow { position: absolute; top: 50%; left: 50%; width: 9rem; height: 9rem; border-radius: 999px; background: radial-gradient(circle, rgb(132 208 192 / 26%) 0%, transparent 72%); transform: translate(-50%, -50%); pointer-events: none; }
.killer-svg { position: relative; width: 8.75rem; height: 8.75rem; filter: drop-shadow(0 8px 18px rgb(0 0 0 / 28%)); }
.killer-summary-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .5rem; margin: 0; padding-top: .9rem; border-top: 1px solid rgb(255 255 255 / 16%); text-align: center; }
.killer-summary-grid dt { color: rgb(220 239 235 / 72%); font-size: .72rem; }
.killer-summary-grid dd { margin: .15rem 0 0; font-size: .92rem; font-weight: 700; }
.killer-setup-panel { display: grid; gap: 1rem; align-content: start; padding: clamp(1.15rem, 3vw, 1.65rem); }
.setup-card.panel-card { display: grid; gap: .9rem; padding: 0; border: 0; border-radius: 0; background: transparent; box-shadow: none; }
.setup-card__header h3 { margin: 0; font-size: 1.05rem; font-weight: 750; }
.setup-card__header p { margin: .2rem 0 0; color: var(--color-ink-muted); font-size: .88rem; }
.killer-layout { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(16rem, .8fr); gap: 1rem; align-items: start; }
.resume-card { border-color: color-mix(in srgb, var(--color-accent) 35%, var(--color-line)); background: color-mix(in srgb, var(--color-surface) 78%, var(--color-accent-soft)); }
.resume-tag { color: var(--color-accent); font-size: .72rem; font-weight: 750; letter-spacing: .04em; text-transform: uppercase; }
.board-column, .panel-card { display: grid; min-width: 0; gap: .8rem; }
.board-column { justify-items: center; padding: clamp(.75rem, 2.5vw, 1.25rem); background: var(--color-surface); border: 1px solid var(--color-line); border-radius: var(--radius-lg); }
.panel-card { padding: 1rem; background: var(--color-surface); border: 1px solid var(--color-line); border-radius: var(--radius-lg); }
.panel-card h2 { margin: 0; font-size: 1.05rem; }
.panel-card p { margin: 0; color: var(--color-ink-muted); font-size: .88rem; }
.meta-line { font-size: .8rem; }
.mode-pill { border-radius: 99px; padding: .3rem .7rem; background: var(--color-accent-soft); color: var(--color-accent); font-size: .8rem; font-weight: 750; }
.primary-button, .secondary-button { min-height: 2.75rem; padding: .55rem 1rem; border-radius: var(--radius-sm); font-weight: 700; }
.primary-button { border: 0; background: var(--color-accent); color: var(--color-accent-ink); }
.secondary-button { border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink); }
@media (max-width: 760px) { .killer-setup-shell, .killer-layout { grid-template-columns: minmax(0, 1fr); } }
@media (max-width: 560px) { .killer-header { gap: .45rem; } .meta-stats { justify-content: flex-end; gap: .45rem; } .exit-label { display: none; } }
@media (max-width: 390px) { .killer-header { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: .2rem .5rem; } .meta-stats { grid-column: 1 / -1; justify-content: flex-start; padding-left: .15rem; } }
@media (max-width: 400px) { .meta-stats { gap: .55rem; } .meta-stats :deep(.timer-label) { display: none; } }
@media (orientation: portrait) { .killer-page { display: flex; min-height: calc(100dvh - 2rem); padding-bottom: 5.25rem; flex-direction: column; } .killer-layout { display: flex; flex: 1; flex-direction: column; align-items: stretch; width: 100%; min-width: 0; min-height: 0; align-self: stretch; } .board-column { display: flex; flex: 1 1 auto; width: 100%; min-width: 0; flex-direction: column; align-self: stretch; align-items: center; justify-content: flex-start; gap: .65rem; padding: .25rem 0; border: 0; border-radius: 0; background: transparent; } .board-column :deep(.sudoku-board), .board-column :deep(.number-pad) { width: min(100%, 31rem); align-self: center; } .action-toolbar { position: fixed; z-index: 20; right: max(.75rem, env(safe-area-inset-right)); bottom: 0; left: max(.75rem, env(safe-area-inset-left)); width: min(calc(100% - 1.5rem), 31rem); margin-inline: auto; padding: .55rem .5rem max(.55rem, env(safe-area-inset-bottom)); border: 1px solid var(--color-line); border-bottom: 0; border-radius: 1rem 1rem 0 0; background: var(--color-canvas); box-shadow: 0 -.5rem 1.5rem rgb(0 0 0 / 12%); } }
</style>
