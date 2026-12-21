<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import type { ActiveGameSnapshot } from '../api/ActiveGameSnapshot'
import { loadActiveGame } from '../api/gameStorage'
import ActionToolbar from '../../../shared/ui/ActionToolbar.vue'
import ConfirmDialog from '../../../shared/ui/ConfirmDialog.vue'
import GameResultDialog from '../../../shared/ui/GameResultDialog.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import GameTimer from '../../../shared/ui/GameTimer.vue'
import NumberPad from '../../../shared/ui/NumberPad.vue'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import SudokuBoard from '../../../shared/ui/SudokuBoard.vue'
import { formatDuration } from '../../../shared/timer/formatDuration'
import { recordGameResult } from '../../timed/api/timedChallenge'
import { tickCountdown } from '../../timed/api/countdown'
import { loadContentProgress, saveContentProgress } from '../../../shared/api/contentProgress'
import { CITY_CAMPAIGN_PROGRESS_ID, completeCityLevel, type CityCampaignProgress } from '../../cityAdventure/api/cityCampaign'
import { recordTournamentRound, TOURNAMENT_PROGRESS_ID, type TournamentProgress } from '../../tournament/api/tournament'
import {
  CLASSIC_DIFFICULTY_OPTIONS,
  classicDifficultyLabel,
  type ClassicDifficulty,
} from '../api/classicGenerator'
import { useClassicGame } from '../composables/useClassicGame'

const route = useRoute()
const router = useRouter()
const game = useClassicGame()

const showHintConfirm = ref(false)
const showRestartConfirm = ref(false)
const showSurrenderConfirm = ref(false)
const resultDismissed = ref(false)
const restoreToast = ref('')
const pendingDifficulty = ref<ClassicDifficulty | null>(null)
const pendingRestartMode = ref<string | null>(null)
const pendingSeed = ref<string | undefined>()
const savedUnfinishedSnapshot = ref<ActiveGameSnapshot | null>(null)
const countdownSeconds = ref<number | null>(null)
let countdownHandle: ReturnType<typeof setInterval> | null = null
let restoreToastHandle: ReturnType<typeof setTimeout> | null = null

const savedFilledCount = computed(() =>
  savedUnfinishedSnapshot.value ? savedUnfinishedSnapshot.value.entries.filter((value) => value !== 0).length : 0,
)
const hasPendingUnfinished = computed(() => game.isUnfinishedGame.value || savedUnfinishedSnapshot.value !== null)

const difficultyLabel = computed(() =>
  classicDifficultyLabel(game.activeSnapshot.value?.difficulty ?? game.selectedDifficulty.value),
)
const currentMode = computed(() => game.activeSnapshot.value?.mode ?? (typeof route.query.mode === 'string' ? route.query.mode : 'classic'))
const activeVariant = computed(() => currentMode.value === 'sudoku-x' || currentMode.value === 'hyper' ? currentMode.value : 'classic')
const activeContentRoute = computed(() => {
  const id = currentContentId()
  if (id === CITY_CAMPAIGN_PROGRESS_ID) return '/cities'
  if (id === TOURNAMENT_PROGRESS_ID) return '/tournament'
  return null
})
const modeLabel = computed(() => {
  const id = currentContentId()
  if (id === CITY_CAMPAIGN_PROGRESS_ID) return 'Petualangan Kota'
  if (id === TOURNAMENT_PROGRESS_ID) return 'Turnamen Berwaktu'
  if (currentMode.value === 'daily') return 'Daily Challenge'
  if (currentMode.value === 'timed') return 'Turnamen Berwaktu'
  if (currentMode.value === 'sudoku-x') return 'Sudoku X'
  if (currentMode.value === 'hyper') return 'Hyper Sudoku'
  return 'Classic'
})
const variantRuleDescription = computed(() => {
  if (activeVariant.value === 'sudoku-x') return 'Isi tiap baris, kolom, kotak 3×3, dan kedua diagonal utama dengan angka 1–9 tanpa pengulangan.'
  if (activeVariant.value === 'hyper') return 'Isi tiap baris, kolom, kotak 3×3, dan empat region bergaris dengan angka 1–9 tanpa pengulangan.'
  return ''
})
const resultActionLabel = computed(() => {
  const id = currentContentId()
  if (id === CITY_CAMPAIGN_PROGRESS_ID) return 'Kembali ke Petualangan Kota'
  if (id === TOURNAMENT_PROGRESS_ID) return 'Lanjut di Turnamen'
  return 'Main puzzle baru'
})
const resultType = computed<'win' | 'surrender' | 'timeout' | 'mistakes'>(() => {
  const snapshot = game.activeSnapshot.value
  if (snapshot?.timedOut) return 'timeout'
  if ((snapshot?.mistakes ?? 0) >= 3) return 'mistakes'
  if (snapshot?.abandoned) return 'surrender'
  if (snapshot && game.entries.value.every((value, index) => value === snapshot.solution[index])) return 'win'
  return 'surrender'
})

function handleResultAction() {
  if (activeContentRoute.value) {
    void router.push(activeContentRoute.value)
    return
  }
  requestNewGame()
}

function requestNewGame(difficulty: ClassicDifficulty = game.selectedDifficulty.value, seed?: string) {
  if (game.isGenerating.value) return
  const contentId = currentContentId()
  const requestedSeed =
    seed ??
    (contentId
      ? game.activeSnapshot.value?.seed ?? (typeof route.query.seed === 'string' ? route.query.seed : undefined)
      : undefined)
  if (!['classic', 'sudoku-x', 'hyper'].includes(currentMode.value)) {
    pendingRestartMode.value = currentMode.value
    if (game.isUnfinishedGame.value) showRestartConfirm.value = true
    else confirmNewGame()
    return
  }
  if (hasPendingUnfinished.value) {
    pendingDifficulty.value = difficulty
    pendingSeed.value = requestedSeed
    showRestartConfirm.value = true
    return
  }
  resultDismissed.value = false
  savedUnfinishedSnapshot.value = null
  void game.startNewGame(difficulty, requestedSeed, contentId, currentContentItemId(), currentContentLevel(), null, activeVariant.value)
}

function currentContentId(): string | undefined {
  return (typeof route.query.contentId === 'string' ? route.query.contentId : typeof route.query.collection === 'string' ? route.query.collection : undefined) ?? game.activeSnapshot.value?.contentId ?? undefined
}

function currentContentItemId(): string | undefined {
  return (typeof route.query.contentItemId === 'string' ? route.query.contentItemId : typeof route.query.collectionLevel === 'string' ? route.query.collectionLevel : undefined) ?? game.activeSnapshot.value?.contentItemId ?? undefined
}

function currentContentLevel(): number | undefined {
  return (typeof route.query.contentLevel === 'string' ? Number(route.query.contentLevel) : undefined) ?? game.activeSnapshot.value?.contentLevel ?? (currentContentItemId() ? Number(currentContentItemId()) : undefined)
}

async function confirmNewGame() {
  if (pendingRestartMode.value) {
    const mode = pendingRestartMode.value
    pendingRestartMode.value = null
    showRestartConfirm.value = false
    void router.push(mode === 'daily' ? '/daily' : '/tournament')
    return
  }
  resultDismissed.value = false
  savedUnfinishedSnapshot.value = null
  const target = pendingDifficulty.value ?? game.selectedDifficulty.value
  showRestartConfirm.value = false
  pendingDifficulty.value = null
  const mode = activeVariant.value
  await router.replace({ path: '/classic', query: mode === 'classic' ? {} : { mode } })
  void game.startNewGame(target, pendingSeed.value, currentContentId(), currentContentItemId(), currentContentLevel(), null, mode)
  pendingSeed.value = undefined
}

async function resumeSavedClassic() {
  if (!savedUnfinishedSnapshot.value || game.isGenerating.value) return
  savedUnfinishedSnapshot.value = null
  const mode = activeVariant.value
  await router.replace({ path: '/classic', query: mode === 'classic' ? {} : { mode } })
  await game.restoreActiveGame(mode)
}

function cancelNewGame() {
  showRestartConfirm.value = false
  pendingDifficulty.value = null
  pendingRestartMode.value = null
  pendingSeed.value = undefined
}

function retryCurrentGame() {
  const seed = typeof route.query.seed === 'string' ? route.query.seed : undefined
  void game.startNewGame(game.selectedDifficulty.value, seed, currentContentId(), currentContentItemId(), currentContentLevel(), null, activeVariant.value)
}

function confirmSurrender() {
  showSurrenderConfirm.value = false
  const snapshot = game.activeSnapshot.value
  if (!snapshot || game.completed.value) return
  game.completed.value = true
  snapshot.completed = true
  snapshot.abandoned = true
  game.persistSnapshot()
}

function cancelSurrender() { showSurrenderConfirm.value = false }

function requestHintWithConfirm() {
  if (!game.canHint.value || game.isGenerating.value) return
  showHintConfirm.value = true
}

function confirmHint() {
  showHintConfirm.value = false
  void game.applyHint()
}

function cancelHint() {
  showHintConfirm.value = false
}

function handleKeydown(event: KeyboardEvent) {
  if (
    showHintConfirm.value ||
    showRestartConfirm.value ||
    showSurrenderConfirm.value ||
    (game.completed.value && !resultDismissed.value)
  ) {
    return
  }
  const target = event.target as HTMLElement | null
  if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) return

  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') {
    event.preventDefault()
    if (event.shiftKey) {
      void game.redo()
    } else {
      void game.undo()
    }
    return
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'y') {
    event.preventDefault()
    void game.redo()
    return
  }

  if (event.ctrlKey || event.metaKey || event.altKey) return

  if (/^[1-9]$/.test(event.key)) {
    event.preventDefault()
    void game.inputDigit(Number(event.key))
    return
  }
  if (event.key === 'Backspace' || event.key === 'Delete') {
    event.preventDefault()
    void game.eraseSelectedCell()
    return
  }
  if (event.key.toLowerCase() === 'n') {
    event.preventDefault()
    game.toggleNotesMode()
  }
}

function startCountdownTimer() {
  if (countdownHandle !== null) {
    clearInterval(countdownHandle)
    countdownHandle = null
  }
  const active = game.activeSnapshot.value
  if (!active || active.mode !== 'timed') return
  countdownSeconds.value = active.remainingSeconds
  countdownHandle = setInterval(() => {
    if (game.isPausedByLifecycle.value || game.completed.value || countdownSeconds.value === null) return
    countdownSeconds.value = tickCountdown(countdownSeconds.value)
    const snapshot = game.activeSnapshot.value
    if (!snapshot) return
    snapshot.remainingSeconds = countdownSeconds.value
    if (countdownSeconds.value === 0) {
      snapshot.timedOut = true
      game.completed.value = true
      game.persistSnapshot()
      void recordGameResult(snapshot, false).catch((cause: unknown) => {
        game.storageWarning.value = toAppIpcError(
          cause,
          'Hasil waktu habis gagal dicatat.',
        ).message
      })
    } else game.persistSnapshot()
  }, 1000)
}

async function initializeFromRoute() {
  const mode = typeof route.query.mode === 'string' ? route.query.mode : 'classic'
  const isVariantMode = mode === 'sudoku-x' || mode === 'hyper'
  const isSetupMode = route.query.setup === '1' && (mode === 'classic' || isVariantMode) && route.query.start !== '1'

  if (isSetupMode) {
    game.activeSnapshot.value = null
    game.completed.value = false
    game.errorMessage.value = ''
    game.statusMessage.value = ''
    game.needsStorageReset.value = false
    savedUnfinishedSnapshot.value = null
    if (isTauri()) {
      try {
        const saved = await loadActiveGame(mode)
        if (saved && !saved.completed) {
          savedUnfinishedSnapshot.value = saved
          game.selectedDifficulty.value = saved.difficulty as ClassicDifficulty
        }
      } catch (cause) {
        const appError = toAppIpcError(cause, 'Progres lokal gagal dipulihkan.')
        game.errorMessage.value = appError.message
        game.needsStorageReset.value =
          appError.code === 'STORAGE_CORRUPT_DATA' ||
          appError.code === 'STORAGE_UNSUPPORTED_SCHEMA'
      }
    }
    return
  }

  await game.restoreActiveGame(mode)
  if (mode === 'timed' && game.activeSnapshot.value) {
    startCountdownTimer()
  }

  const queryDifficulty = route.query.difficulty
  const querySeed = typeof route.query.seed === 'string' ? route.query.seed : undefined
  const rawTimeLimit = typeof route.query.timeLimit === 'string' ? Number(route.query.timeLimit) : null
  const queryTimeLimit = rawTimeLimit !== null && Number.isInteger(rawTimeLimit) && rawTimeLimit > 0 ? rawTimeLimit : null
  const autoStart = route.query.start === '1'
  const validOption = CLASSIC_DIFFICULTY_OPTIONS.find((item) => item.value === queryDifficulty)
  if (validOption) {
    game.selectedDifficulty.value = validOption.value
    if (autoStart && !game.errorMessage.value) {
      pendingDifficulty.value = validOption.value
      pendingSeed.value = querySeed
      if (game.isUnfinishedGame.value) showRestartConfirm.value = true
      else {
        const contentId = currentContentId()
        const contentItemId = currentContentItemId()
        const contentLevel = currentContentLevel()
        const seed = typeof route.query.seed === 'string' ? route.query.seed : undefined
        const query = contentId && contentItemId && contentLevel
          ? { ...(mode === 'timed' ? { mode: 'timed' } : {}), contentId, contentItemId, contentLevel: String(contentLevel), ...(seed ? { seed } : {}) }
          : isVariantMode
            ? { mode }
            : {}
        await router.replace({ path: '/classic', query })
        const gameMode = isVariantMode ? mode : 'classic'
        await game.startNewGame(validOption.value, querySeed, contentId, contentItemId, contentLevel, queryTimeLimit, gameMode)
        if (game.activeSnapshot.value?.mode === 'timed') startCountdownTimer()
        pendingDifficulty.value = null
        pendingSeed.value = undefined
      }
    }
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeydown)
  await initializeFromRoute()
})

watch(
  () => [route.query.mode, route.query.setup] as const,
  ([nextMode, nextSetup], [prevMode, prevSetup]) => {
    if (nextSetup === '1' && (nextMode !== prevMode || nextSetup !== prevSetup)) {
      void initializeFromRoute()
    }
  },
)

watch(() => game.completed.value, async (completed) => {
  if (!completed) {
    resultDismissed.value = false
    return
  }
  const snapshot = game.activeSnapshot.value
  const levelId = snapshot?.contentLevel
  if (!snapshot || typeof levelId !== 'number' || !Number.isInteger(levelId)) return
  try {
    if (snapshot.contentId === TOURNAMENT_PROGRESS_ID && snapshot.contentItemId) {
      const current = await loadContentProgress<TournamentProgress | null>(TOURNAMENT_PROGRESS_ID, null)
      if (!current || current.runId !== snapshot.contentItemId) return
      const solved = !snapshot.abandoned && !snapshot.timedOut && game.entries.value.every((value, index) => value === snapshot.solution[index])
      await saveContentProgress(TOURNAMENT_PROGRESS_ID, recordTournamentRound(current, levelId, solved, game.elapsedSeconds.value, game.hintsUsed.value))
      return
    }
    if (snapshot.abandoned || snapshot.timedOut) return
    if (snapshot.contentId === CITY_CAMPAIGN_PROGRESS_ID && snapshot.contentItemId) {
      const current = await loadContentProgress<CityCampaignProgress | null>(CITY_CAMPAIGN_PROGRESS_ID, null)
      if (!current) return
      await saveContentProgress(CITY_CAMPAIGN_PROGRESS_ID, completeCityLevel(current, snapshot.contentItemId, levelId))
    }
  } catch (cause) {
    game.storageWarning.value = toAppIpcError(cause, 'Progres konten lokal gagal disimpan.').message
  }
}, { immediate: true })

watch(() => game.statusMessage.value, (message) => {
  if (!message.includes('sebelumnya dipulihkan.')) return
  restoreToast.value = message
  if (restoreToastHandle !== null) clearTimeout(restoreToastHandle)
  restoreToastHandle = setTimeout(() => {
    restoreToast.value = ''
    restoreToastHandle = null
  }, 3200)
})

onBeforeUnmount(() => {
  if (countdownHandle !== null) clearInterval(countdownHandle)
  if (restoreToastHandle !== null) clearTimeout(restoreToastHandle)
  window.removeEventListener('keydown', handleKeydown)
  game.persistSnapshot()
})
</script>

<template>
  <div class="classic-page" :class="{ 'is-playing': game.hasActiveGame.value && !game.completed.value }">
    <div v-if="restoreToast" class="restore-toast" role="status" aria-live="polite">
      <span class="toast-mark" aria-hidden="true">✓</span>
      <span>{{ restoreToast }}</span>
      <button type="button" aria-label="Tutup pemberitahuan" @click="restoreToast = ''">×</button>
    </div>

    <section class="game-topbar">
      <div class="mode-meta">
        <button type="button" class="exit-game-button" aria-label="Kembali ke Beranda" @click="router.push('/')">
          <span aria-hidden="true">←</span><span class="exit-label">Beranda</span>
        </button>
        <span class="mode-pill">{{ modeLabel }}</span>
        <strong v-if="game.hasActiveGame.value" class="difficulty-badge">
          {{ difficultyLabel }}
        </strong>
      </div>
      <div v-if="game.hasActiveGame.value" class="meta-stats">
        <GameTimer
          :seconds="game.elapsedSeconds.value"
          :paused="game.isPausedByLifecycle.value"
        />
        <span class="hint-counter" :aria-label="`Petunjuk digunakan: ${game.hintsUsed.value}`">
          Petunjuk: <strong>{{ game.hintsUsed.value }}</strong>
        </span>
        <span v-if="countdownSeconds !== null" class="hint-counter">Sisa: {{ formatDuration(countdownSeconds) }}</span>
        <span class="mistake-counter" :class="{ 'is-critical': (game.activeSnapshot.value?.mistakes ?? 0) >= 2 }" aria-live="polite">
          Sisa <strong>{{ Math.max(0, 3 - (game.activeSnapshot.value?.mistakes ?? 0)) }}/3</strong>
        </span>
      </div>
    </section>

    <StatusBanner
      v-if="game.errorMessage.value"
      kind="error"
      :message="game.errorMessage.value"
      :action-label="
        game.needsStorageReset.value
          ? 'Hapus data rusak & mulai ulang'
          : !game.isGenerating.value
            ? 'Coba lagi'
            : undefined
      "
      @action="
        game.needsStorageReset.value
          ? game.resetCorruptGame(currentMode)
          : retryCurrentGame()
      "
    />
    <StatusBanner
      v-if="game.storageWarning.value"
      kind="error"
      :message="game.storageWarning.value"
    />
    <StatusBanner
      v-if="game.statusMessage.value && !game.statusMessage.value.includes('sebelumnya dipulihkan.')"
      :kind="game.completed.value ? 'success' : 'info'"
      :message="game.statusMessage.value"
    />

    <section v-if="game.completed.value" class="completion-card" aria-label="Ringkasan selesai">
      <div>
        <h2>{{ resultType === 'timeout' ? 'Waktu tantangan habis' : resultType === 'mistakes' ? 'Kesempatan habis' : resultType === 'win' ? 'Puzzle selesai' : 'Permainan dihentikan' }}</h2>
        <p>
          Waktu: <strong>{{ formatDuration(game.elapsedSeconds.value) }}</strong> · Petunjuk:
          <strong>{{ game.hintsUsed.value }}</strong>
        </p>
      </div>
      <button type="button" class="primary-button" @click="handleResultAction()">
        {{ resultActionLabel }}
      </button>
    </section>

    <section class="play-layout" :class="{ 'is-setup': !game.hasActiveGame.value }">
      <div v-if="game.hasActiveGame.value" class="board-column">
        <p v-if="variantRuleDescription" class="meta-line variant-rule-note">{{ variantRuleDescription }}</p>
        <SudokuBoard
          :grid="game.entries.value"
          :initial-grid="game.initialGrid.value"
          :notes="game.notes.value"
          :selected-index="game.selectedIndex.value"
          :active-digit="game.activeDigit.value"
          :conflicting-indices="game.conflictingIndices.value"
          :wrong-indices="game.wrongIndices.value"
          :variant="activeVariant"
          :disabled="!game.hasActiveGame.value || game.completed.value || game.isGenerating.value"
          @select="game.selectCell"
        />

        <NumberPad
          :counts="game.digitCounts.value"
          :active-digit="game.activeDigit.value"
          :disabled="!game.hasActiveGame.value || game.completed.value || game.isGenerating.value"
          @choose="game.inputDigit"
        />

        <ActionToolbar
          :can-undo="game.canUndo.value"
          :can-redo="game.canRedo.value"
          :can-erase="game.canErase.value"
          :notes-mode="game.notesMode.value"
          :can-hint="game.canHint.value"
          :can-surrender="game.isUnfinishedGame.value"
          :disabled="!game.hasActiveGame.value || game.completed.value || game.isGenerating.value"
          @undo="game.undo"
          @redo="game.redo"
          @erase="game.eraseSelectedCell"
          @toggle-notes="game.toggleNotesMode"
          @hint="requestHintWithConfirm"
          @surrender="showSurrenderConfirm = true"
        />
      </div>

      <aside
        class="side-panel"
        :class="{ 'is-hidden-portrait': game.hasActiveGame.value && !game.completed.value }"
        :aria-label="`Pengaturan permainan ${modeLabel}`"
      >
        <div v-if="!game.hasActiveGame.value && savedUnfinishedSnapshot" class="panel-card resume-card">
          <p class="eyebrow">PERMAINAN AKTIF</p>
          <h2>{{ modeLabel }} · {{ classicDifficultyLabel(savedUnfinishedSnapshot.difficulty) }}</h2>
          <p class="panel-hint">
            {{ savedFilledCount }}/81 sel terisi · Waktu <strong>{{ formatDuration(savedUnfinishedSnapshot.elapsedSeconds) }}</strong>
            · Petunjuk {{ savedUnfinishedSnapshot.hintsUsed }}
          </p>
          <button
            type="button"
            class="primary-button"
            :disabled="game.isGenerating.value"
            @click="resumeSavedClassic"
          >
            Lanjutkan permainan
          </button>
        </div>

        <div v-if="!game.hasActiveGame.value || game.completed.value" class="panel-card">
          <h2>Permainan Baru</h2>
          <p class="panel-hint">
            {{ variantRuleDescription || 'Pilih tingkat kesulitan. Puzzle dibuat lokal dengan verifikasi solusi unik.' }}
          </p>
          <DifficultyPicker
            v-if="['classic', 'sudoku-x', 'hyper'].includes(currentMode)"
            v-model="game.selectedDifficulty.value"
            :options="CLASSIC_DIFFICULTY_OPTIONS"
            :disabled="game.isGenerating.value"
            :aria-label="`Tingkat kesulitan ${modeLabel}`"
          />

          <div class="panel-actions">
            <button
              type="button"
              class="primary-button"
              :disabled="game.isGenerating.value"
              @click="requestNewGame()"
            >
              {{
                game.isGenerating.value
                  ? 'Membuat puzzle…'
                  : game.hasActiveGame.value
                    ? 'Mulai ulang'
                    : 'Mulai bermain'
              }}
            </button>
            <button
              v-if="game.isGenerating.value"
              type="button"
              class="secondary-button"
              :disabled="game.isCancelling.value"
              @click="game.cancelCurrentGeneration()"
            >
              {{ game.isCancelling.value ? 'Membatalkan…' : 'Batalkan generasi' }}
            </button>
          </div>
        </div>

        <div class="panel-card shortcuts-card">
          <h3>Pintasan Keyboard</h3>
          <ul>
            <li><kbd>1</kbd>–<kbd>9</kbd>: Isi angka atau sorot angka sejenis</li>
            <li><kbd>Panah</kbd>: Pindah sel</li>
            <li><kbd>N</kbd>: Ubah mode Catatan</li>
            <li><kbd>Backspace</kbd> / <kbd>Del</kbd>: Hapus sel</li>
            <li><kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Y</kbd>: Urungkan / Ulangi</li>
          </ul>
        </div>
      </aside>
    </section>

    <ConfirmDialog
      :open="showHintConfirm"
      title="Gunakan petunjuk?"
      message="Satu sel kosong akan diisi dengan angka dari solusi dan penghitung petunjuk bertambah satu."
      confirm-label="Pakai petunjuk"
      cancel-label="Batal"
      @confirm="confirmHint"
      @cancel="cancelHint"
    />

    <ConfirmDialog
      :open="showRestartConfirm"
      :title="['classic', 'sudoku-x', 'hyper'].includes(currentMode) ? 'Mulai ulang permainan?' : 'Mulai tantangan baru?'"
      :message="`Permainan ${modeLabel} saat ini belum selesai. Progres yang belum selesai akan digantikan.`"
      confirm-label="Mulai baru"
      cancel-label="Lanjut main"
      :danger="true"
      @confirm="confirmNewGame"
      @cancel="cancelNewGame"
    />

    <ConfirmDialog
      :open="showSurrenderConfirm"
      icon="🏳️"
      title="Menyerah dari permainan?"
      message="Permainan akan dihentikan dan progres saat ini disimpan. Kamu tidak akan dicatat sebagai pemenang."
      confirm-label="Ya, menyerah"
      cancel-label="Lanjut bermain"
      :danger="true"
      @confirm="confirmSurrender"
      @cancel="cancelSurrender"
    />

    <GameResultDialog
      :open="game.completed.value && !resultDismissed"
      :result="resultType"
      :time="formatDuration(game.elapsedSeconds.value)"
      :hints="game.hintsUsed.value"
      :action-label="resultActionLabel"
      @new-game="handleResultAction()"
      @dismiss="resultDismissed = true"
    />
  </div>
</template>

<style scoped>
.classic-page {
  display: grid;
  gap: 0.7rem;
}

.game-topbar {
  display: flex;
  flex-wrap: nowrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.6rem;
  min-width: 0;
}

.restore-toast {
  position: fixed;
  z-index: 20;
  top: max(1rem, env(safe-area-inset-top));
  left: 50%;
  display: flex;
  width: min(calc(100vw - 2rem), 26rem);
  align-items: center;
  gap: 0.65rem;
  padding: 0.7rem 0.8rem;
  transform: translateX(-50%);
  border: 1px solid var(--color-line);
  border-radius: 0.9rem;
  background: var(--color-surface);
  box-shadow: 0 0.6rem 2rem rgb(0 0 0 / 18%);
  color: var(--color-ink);
  font-size: 0.88rem;
  animation: toast-enter 180ms ease-out;
}

.toast-mark {
  display: grid;
  width: 1.5rem;
  height: 1.5rem;
  flex: 0 0 auto;
  place-items: center;
  border-radius: 50%;
  background: var(--color-accent-soft);
  color: var(--color-accent);
  font-weight: 800;
}

.restore-toast button {
  margin-left: auto;
  padding: 0.1rem 0.3rem;
  border: 0;
  background: transparent;
  color: var(--color-ink-muted);
  font-size: 1.25rem;
}

@keyframes toast-enter {
  from { opacity: 0; transform: translate(-50%, -0.4rem); }
  to { opacity: 1; transform: translate(-50%, 0); }
}

.exit-game-button {
  display: inline-flex;
  min-height: 2rem;
  align-items: center;
  gap: 0.35rem;
  padding: 0.25rem 0.6rem;
  border: 1px solid var(--color-line);
  border-radius: 999px;
  background: var(--color-surface);
  color: var(--color-ink-muted);
  font-size: 0.8rem;
  font-weight: 650;
}

.exit-game-button:hover {
  border-color: var(--color-accent);
  color: var(--color-accent);
}

.mode-meta,
.meta-stats {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.45rem;
  min-width: 0;
}

.meta-stats {
  justify-content: flex-end;
  flex-wrap: nowrap;
  gap: 0.7rem;
}

.mode-pill {
  padding: 0.25rem 0.6rem;
  border-radius: 99px;
  background: var(--color-accent-soft);
  color: var(--color-accent);
  font-size: 0.76rem;
  font-weight: 750;
}

.difficulty-badge {
  font-size: 0.92rem;
  color: var(--color-ink);
}

.hint-counter {
  padding: 0;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
  white-space: nowrap;
}

.meta-stats :deep(.game-timer) {
  gap: 0.3rem;
  padding: 0;
  border: 0;
  background: transparent;
}

.meta-stats :deep(.timer-label) {
  font-size: 0.72rem;
}

.meta-stats :deep(.timer-value) {
  font-size: 0.84rem;
}

@media (max-width: 560px) {
  .game-topbar {
    display: flex;
    gap: 0.45rem;
  }

  .meta-stats {
    justify-content: flex-end;
    gap: 0.45rem;
  }

  .exit-label {
    display: none;
  }
}

@media (max-width: 390px) {
  .game-topbar {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 0.2rem 0.5rem;
  }

  .meta-stats {
    grid-column: 1 / -1;
    justify-content: flex-start;
    padding-left: 0.15rem;
  }
}

@media (max-width: 400px) {
  .meta-stats {
    gap: 0.55rem;
  }

  .meta-stats :deep(.timer-label) {
    display: none;
  }
}

.hint-counter strong {
  color: var(--color-ink);
}

.mistake-counter {
  color: var(--color-ink-muted);
  font-size: 0.76rem;
  white-space: nowrap;
}

.mistake-counter strong { color: var(--color-ink); }
.mistake-counter.is-critical,
.mistake-counter.is-critical strong { color: var(--color-danger); }

.completion-card {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.2rem;
  border: 1px solid var(--color-accent);
  border-radius: var(--radius-lg);
  background: var(--color-accent-soft);
}

.completion-card h2 {
  margin: 0 0 0.25rem;
  color: var(--color-accent);
  font-size: 1.15rem;
}

.completion-card p {
  margin: 0;
  color: var(--color-ink);
}

.play-layout {
  display: grid;
  grid-template-columns: minmax(0, 1.2fr) minmax(16rem, 0.8fr);
  align-items: start;
  gap: 1.25rem;
}

.play-layout.is-setup {
  grid-template-columns: minmax(0, 34rem);
}

.resume-card {
  border-color: color-mix(in srgb, var(--color-accent) 35%, var(--color-line));
  background: color-mix(in srgb, var(--color-surface) 78%, var(--color-accent-soft));
}

.variant-rule-note {
  width: min(100%, 31rem);
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
  line-height: 1.4;
  text-align: center;
}

.board-column {
  display: flex;
  min-width: 0;
  flex-direction: column;
  align-items: center;
  gap: 0.6rem;
  padding: clamp(0.75rem, 2.5vw, 1.25rem);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.side-panel {
  display: grid;
  gap: 1rem;
  min-width: 0;
}


.panel-card {
  padding: 1.1rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.panel-card h2,
.panel-card h3 {
  margin: 0 0 0.4rem;
  font-size: 1.05rem;
}

.panel-hint {
  margin: 0 0 0.9rem;
  color: var(--color-ink-muted);
  font-size: 0.85rem;
  line-height: 1.45;
}

.panel-actions {
  display: grid;
  gap: 0.5rem;
  margin-top: 1rem;
}

.primary-button,
.secondary-button {
  min-height: 2.8rem;
  padding: 0.55rem 1rem;
  border-radius: var(--radius-sm);
  font-weight: 700;
}

.primary-button {
  border: 0;
  background: var(--color-accent);
  color: var(--color-accent-ink);
}

.primary-button:disabled {
  cursor: wait;
  opacity: 0.7;
}

.secondary-button {
  border: 1px solid var(--color-line);
  background: var(--color-surface);
  color: var(--color-ink);
}

.shortcuts-card ul {
  display: grid;
  gap: 0.4rem;
  margin: 0.5rem 0 0;
  padding-left: 1.1rem;
  color: var(--color-ink-muted);
  font-size: 0.82rem;
}

.shortcuts-card kbd {
  padding: 0.1rem 0.3rem;
  border: 1px solid var(--color-line);
  border-radius: 0.25rem;
  background: var(--color-canvas);
  color: var(--color-ink);
  font-size: 0.75rem;
}

@media (max-width: 820px) {
  .play-layout {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 400px) {
  .board-column,
  .panel-card {
    padding: 0.65rem;
    border-radius: var(--radius-md);
  }
}

@media (orientation: portrait) {
  .classic-page {
    display: flex;
    min-height: calc(100dvh - 2rem);
    padding-bottom: 5.25rem;
    flex-direction: column;
  }

  .classic-page.is-playing {
    justify-content: center;
    justify-content: safe center;
  }

  .classic-page.is-playing .play-layout,
  .classic-page.is-playing .variant-rule-note {
  width: min(100%, 31rem);
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
  line-height: 1.4;
  text-align: center;
}

.board-column {
    flex: 0 0 auto;
  }

  .shortcuts-card,
  .side-panel.is-hidden-portrait {
    display: none;
  }

  .play-layout {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: stretch;
    width: 100%;
    min-height: 0;
    align-self: stretch;
  }

  .variant-rule-note {
  width: min(100%, 31rem);
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
  line-height: 1.4;
  text-align: center;
}

.board-column {
    flex: 1;
    width: 100%;
    align-self: stretch;
    justify-content: center;
    justify-content: safe center;
    gap: 0.65rem;
    padding: 0.25rem 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
  }

  .board-column :deep(.sudoku-board),
  .board-column :deep(.number-pad) {
    width: min(100%, 31rem);
    align-self: center;
  }

  .action-toolbar {
    position: fixed;
    z-index: 20;
    right: max(0.75rem, env(safe-area-inset-right));
    bottom: 0;
    left: max(0.75rem, env(safe-area-inset-left));
    width: min(calc(100% - 1.5rem), 31rem);
    margin-inline: auto;
    padding: .55rem .5rem max(.55rem, env(safe-area-inset-bottom));
    border: 1px solid var(--color-line);
    border-bottom: 0;
    border-radius: 1rem 1rem 0 0;
    background: var(--color-canvas);
    box-shadow: 0 -0.5rem 1.5rem rgb(0 0 0 / 12%);
  }
}
</style>
