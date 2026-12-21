import { isTauri } from '@tauri-apps/api/core'
import { computed, ref } from 'vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { usePlayTimer } from '../../../shared/timer/usePlayTimer'
import { recordGameResult } from '../../timed/api/timedChallenge'
import type { ActiveGameSnapshot } from '../api/ActiveGameSnapshot'
import {
  CLASSIC_DEFAULT_MAX_ATTEMPTS,
  cancelGeneration,
  evaluateClassicBoard,
  generateClassicRatedPuzzle,
  requestClassicHint,
  startClassicGame,
  startVariantGame,
  type ClassicDifficulty,
} from '../api/classicGenerator'
import type { GameMoveSnapshot } from '../api/GameMoveSnapshot'
import {
  SNAPSHOT_SCHEMA_VERSION,
  deleteActiveGame,
  loadActiveGame,
  recordClassicCompletion,
  saveActiveGame,
} from '../api/gameStorage'

function emptyNotes(): number[][] {
  return Array.from({ length: 81 }, () => [])
}

function cloneNotes(notes: number[][]): number[][] {
  return notes.map((cellNotes) => [...cellNotes])
}

function modeDisplayLabel(mode: string): string {
  if (mode === 'killer') return 'Killer'
  if (mode === 'daily') return 'Daily'
  if (mode === 'timed') return 'Tantangan Waktu'
  if (mode === 'sudoku-x') return 'Sudoku X'
  if (mode === 'hyper') return 'Hyper Sudoku'
  return 'Classic'
}

export function useClassicGame() {
  const activeSnapshot = ref<ActiveGameSnapshot | null>(null)
  const selectedDifficulty = ref<ClassicDifficulty>('easy')
  const entries = ref<number[]>(Array.from({ length: 81 }, () => 0))
  const notes = ref<number[][]>(emptyNotes())
  const selectedIndex = ref<number | null>(null)
  const activeDigit = ref<number | null>(null)
  const notesMode = ref(false)
  const elapsedSeconds = ref(0)
  const hintsUsed = ref(0)
  const completed = ref(false)
  const conflictingIndices = ref<number[]>([])
  const wrongIndices = ref<number[]>([])
  const undoStack = ref<GameMoveSnapshot[]>([])
  const redoStack = ref<GameMoveSnapshot[]>([])

  const isGenerating = ref(false)
  const isCancelling = ref(false)
  const errorMessage = ref('')
  const statusMessage = ref('')
  const needsStorageReset = ref(false)
  const storageWarning = ref('')

  let generationRequestId: string | null = null
  let saveQueue = Promise.resolve()

  const timerActive = computed(() => activeSnapshot.value !== null && !completed.value && !isGenerating.value)
  const { isPausedByLifecycle } = usePlayTimer({
    elapsedSeconds,
    active: timerActive,
    onTick: (seconds) => {
      if (seconds % 5 === 0) {
        persistSnapshot()
      }
    },
  })

  const initialGrid = computed(() => activeSnapshot.value?.puzzle ?? [])
  const hasActiveGame = computed(() => activeSnapshot.value !== null)
  const isUnfinishedGame = computed(() => activeSnapshot.value !== null && !completed.value)

  const digitCounts = computed(() =>
    Array.from({ length: 10 }, (_, digit) =>
      entries.value.reduce((count, value) => count + Number(value === digit), 0),
    ),
  )

  const canUndo = computed(() => !completed.value && undoStack.value.length > 0)
  const canRedo = computed(() => !completed.value && redoStack.value.length > 0)
  const canErase = computed(() => {
    if (completed.value || selectedIndex.value === null || !activeSnapshot.value) return false
    if ((activeSnapshot.value.puzzle[selectedIndex.value] ?? 0) !== 0) return false
    return (
      (entries.value[selectedIndex.value] ?? 0) !== 0 ||
      (notes.value[selectedIndex.value]?.length ?? 0) > 0
    )
  })
  const canHint = computed(() => {
    if (completed.value || !activeSnapshot.value) return false
    return entries.value.some(
      (value, index) => value === 0 && (activeSnapshot.value?.puzzle[index] ?? 0) === 0,
    )
  })

  function buildSnapshot(): ActiveGameSnapshot | null {
    const base = activeSnapshot.value
    if (!base) return null
    return {
      ...base,
      schemaVersion: SNAPSHOT_SCHEMA_VERSION,
      entries: [...entries.value],
      notes: cloneNotes(notes.value),
      elapsedSeconds: elapsedSeconds.value,
      hintsUsed: hintsUsed.value,
      mistakes: base.mistakes ?? 0,
      completed: completed.value,
      undoStack: undoStack.value.map((item) => ({
        ...item,
        previousNotes: [...item.previousNotes],
        nextNotes: [...item.nextNotes],
      })),
      redoStack: redoStack.value.map((item) => ({
        ...item,
        previousNotes: [...item.previousNotes],
        nextNotes: [...item.nextNotes],
      })),
    }
  }

  function persistSnapshot(): void {
    const snapshot = buildSnapshot()
    if (!snapshot || !isTauri()) return

    const save = () => saveActiveGame(snapshot)
    saveQueue = saveQueue.then(save, save)
    void saveQueue.then(
      () => {
        storageWarning.value = ''
      },
      (error: unknown) => {
        const appError = toAppIpcError(error, 'Progres gagal disimpan di perangkat ini.')
        storageWarning.value = `${appError.message} Permainan tetap berjalan di memori.`
      },
    )
  }

  async function evaluateBoardState(recordStatsOnSolve: boolean): Promise<void> {
    const base = activeSnapshot.value
    if (!base) return

    const variant = base.mode === 'sudoku-x' || base.mode === 'hyper' ? base.mode : undefined
    const evaluation = await evaluateClassicBoard(base.puzzle, base.solution, entries.value, variant)
    conflictingIndices.value = evaluation.conflictingCells
    wrongIndices.value = evaluation.wrongCells

    if ((base.mistakes ?? 0) >= 3 && !evaluation.isSolved) {
      completed.value = true
      base.completed = true
      base.abandoned = true
      statusMessage.value = 'Tiga kesalahan. Permainan berakhir.'
      persistSnapshot()
      if (base.mode !== 'classic' && isTauri()) {
        try {
          await recordGameResult(
            { ...base, elapsedSeconds: elapsedSeconds.value, hintsUsed: hintsUsed.value, completed: false, abandoned: true },
            false,
          )
        } catch (error) {
          storageWarning.value = toAppIpcError(error, 'Hasil permainan gagal dicatat.').message
        }
      }
      return
    }

    if (evaluation.isSolved) {
      completed.value = true
      statusMessage.value =
        base.mode === 'killer'
          ? 'Selamat! Puzzle Killer berhasil diselesaikan.'
          : base.mode === 'sudoku-x'
            ? 'Selamat! Puzzle Sudoku X berhasil diselesaikan.'
            : base.mode === 'hyper'
              ? 'Selamat! Puzzle Hyper Sudoku berhasil diselesaikan.'
              : 'Selamat! Puzzle berhasil diselesaikan.'
      persistSnapshot()
      if (recordStatsOnSolve && isTauri()) {
        try {
          if (base.mode === 'classic') {
            await recordClassicCompletion(base.difficulty, elapsedSeconds.value, hintsUsed.value)
          } else {
            await recordGameResult({ ...base, elapsedSeconds: elapsedSeconds.value, hintsUsed: hintsUsed.value, completed: true }, true)
          }
        } catch (error) {
          storageWarning.value = toAppIpcError(
            error,
            'Statistik penyelesaian gagal dicatat.',
          ).message
        }
      }
      return
    }

    if (evaluation.isFull) {
      statusMessage.value =
        'Papan sudah penuh, tetapi masih ada angka yang belum tepat. Periksa sel bertanda silang.'
    } else if (evaluation.conflictingCells.length > 0) {
      statusMessage.value =
        base.mode === 'sudoku-x'
          ? 'Ada konflik angka pada baris, kolom, kotak 3×3, atau diagonal utama.'
          : base.mode === 'hyper'
            ? 'Ada konflik angka pada baris, kolom, kotak 3×3, atau region tambahan.'
            : 'Ada konflik angka pada baris, kolom, atau kotak 3×3.'
    } else {
      statusMessage.value = ''
    }
  }

  function hydrateSnapshot(snapshot: ActiveGameSnapshot): void {
    snapshot.mistakes ??= 0
    activeSnapshot.value = snapshot
    selectedDifficulty.value = snapshot.difficulty as ClassicDifficulty
    entries.value = [...snapshot.entries]
    notes.value = cloneNotes(snapshot.notes)
    elapsedSeconds.value = snapshot.elapsedSeconds
    hintsUsed.value = snapshot.hintsUsed
    completed.value = snapshot.completed
    undoStack.value = [...snapshot.undoStack]
    redoStack.value = [...snapshot.redoStack]
    selectedIndex.value = null
    activeDigit.value = null
    conflictingIndices.value = []
    wrongIndices.value = []
  }

  async function restoreActiveGame(mode = 'classic'): Promise<void> {
    if (!isTauri()) return
    errorMessage.value = ''
    needsStorageReset.value = false
    try {
      const snapshot = await loadActiveGame(mode)
      if (!snapshot) return
      hydrateSnapshot(snapshot)
      await evaluateBoardState(false)
      if (!completed.value && !statusMessage.value) {
        statusMessage.value = `Permainan ${modeDisplayLabel(mode)} sebelumnya dipulihkan.`
      }
    } catch (error) {
      const appError = toAppIpcError(error, 'Progres lokal gagal dipulihkan.')
      errorMessage.value = appError.message
      needsStorageReset.value =
        appError.code === 'STORAGE_CORRUPT_DATA' ||
        appError.code === 'STORAGE_UNSUPPORTED_SCHEMA'
    }
  }

  async function resetCorruptGame(mode = activeSnapshot.value?.mode ?? 'classic'): Promise<void> {
    errorMessage.value = ''
    try {
      await deleteActiveGame(mode)
      needsStorageReset.value = false
      statusMessage.value = 'Data permainan lokal yang bermasalah telah dihapus.'
    } catch (error) {
      errorMessage.value = toAppIpcError(error, 'Data permainan gagal dihapus.').message
    }
  }

  async function startNewGame(
    difficulty: ClassicDifficulty = selectedDifficulty.value,
    seed?: string,
    contentId?: string,
    contentItemId?: string,
    contentLevel?: number,
    timeLimitSeconds?: number | null,
    gameMode: string = 'classic',
  ): Promise<void> {
    errorMessage.value = ''
    statusMessage.value = ''
    storageWarning.value = ''
    selectedDifficulty.value = difficulty
    isGenerating.value = true
    const requestId = crypto.randomUUID()
    generationRequestId = requestId

    try {
      const generated = gameMode === 'sudoku-x' || gameMode === 'hyper'
        ? await startVariantGame(gameMode, difficulty, CLASSIC_DEFAULT_MAX_ATTEMPTS, requestId, seed)
        : contentId && seed
        ? await generateClassicRatedPuzzle(seed, difficulty, CLASSIC_DEFAULT_MAX_ATTEMPTS, requestId)
        : await startClassicGame(difficulty, CLASSIC_DEFAULT_MAX_ATTEMPTS, requestId, seed)
      const snapshot: ActiveGameSnapshot = {
        schemaVersion: SNAPSHOT_SCHEMA_VERSION,
        mode: timeLimitSeconds ? 'timed' : gameMode,
        puzzleId: generated.fingerprint,
        seed: generated.seed,
        generatorVersion: generated.generatorVersion,
        fingerprint: generated.fingerprint,
        difficulty: generated.difficulty,
        difficultyRating: generated.difficultyRating,
        highestTechnique: generated.highestTechnique,
        dailyDate: null,
        timeLimitSeconds: timeLimitSeconds ?? null,
        remainingSeconds: timeLimitSeconds ?? null,
        timedOut: false,
        killerCages: [],
        contentId: contentId ?? null,
        contentItemId: contentItemId ?? null,
        contentLevel: contentLevel ?? null,
        puzzle: [...generated.puzzle],
        solution: [...generated.solution],
        entries: [...generated.puzzle],
        notes: emptyNotes(),
        elapsedSeconds: 0,
        hintsUsed: 0,
        mistakes: 0,
        completed: false,
        abandoned: false,
        undoStack: [],
        redoStack: [],
      }
      hydrateSnapshot(snapshot)
      persistSnapshot()
    } catch (error) {
      const appError = toAppIpcError(
        error,
        `Generator gagal membuat puzzle ${modeDisplayLabel(gameMode)}.`,
      )
      if (appError.code === 'CANCELLED') {
        statusMessage.value = 'Pembuatan puzzle dibatalkan.'
      } else {
        errorMessage.value = appError.message
      }
    } finally {
      isGenerating.value = false
      isCancelling.value = false
      generationRequestId = null
    }
  }

  async function cancelCurrentGeneration(): Promise<void> {
    const requestId = generationRequestId
    if (!requestId || isCancelling.value) return
    isCancelling.value = true
    try {
      const cancelled = await cancelGeneration(requestId)
      if (!cancelled) {
        isCancelling.value = false
      }
    } catch (error) {
      isCancelling.value = false
      errorMessage.value = toAppIpcError(error, 'Permintaan pembatalan gagal dikirim.').message
    }
  }

  function selectCell(index: number): void {
    selectedIndex.value = index
    const value = entries.value[index] ?? 0
    activeDigit.value = value !== 0 ? value : null
  }

  async function inputDigit(digit: number): Promise<void> {
    if (completed.value || isGenerating.value || !activeSnapshot.value) return
    if (digit < 1 || digit > 9) return

    const index = selectedIndex.value
    if (index === null || (activeSnapshot.value.puzzle[index] ?? 0) !== 0) {
      activeDigit.value = digit
      return
    }

    const previousEntry = entries.value[index] ?? 0
    const previousNotes = [...(notes.value[index] ?? [])]

    if (notesMode.value) {
      if (previousEntry !== 0) {
        activeDigit.value = digit
        return
      }
      const nextNotes = previousNotes.includes(digit)
        ? previousNotes.filter((item) => item !== digit)
        : [...previousNotes, digit].sort((a, b) => a - b)

      notes.value[index] = nextNotes
      undoStack.value.push({
        cellIndex: index,
        previousEntry: 0,
        nextEntry: 0,
        previousNotes,
        nextNotes,
        isHint: false,
      })
      redoStack.value = []
      activeDigit.value = digit
      persistSnapshot()
      return
    }

    if (previousEntry === digit && previousNotes.length === 0) {
      activeDigit.value = digit
      return
    }

    if (digit !== (activeSnapshot.value.solution[index] ?? 0)) {
      activeSnapshot.value.mistakes = (activeSnapshot.value.mistakes ?? 0) + 1
    }

    entries.value[index] = digit
    notes.value[index] = []
    undoStack.value.push({
      cellIndex: index,
      previousEntry,
      nextEntry: digit,
      previousNotes,
      nextNotes: [],
      isHint: false,
    })
    redoStack.value = []
    activeDigit.value = digit
    await evaluateBoardState(true)
    persistSnapshot()
  }

  async function eraseSelectedCell(): Promise<void> {
    if (completed.value || isGenerating.value || !activeSnapshot.value) return
    const index = selectedIndex.value
    if (index === null || (activeSnapshot.value.puzzle[index] ?? 0) !== 0) return

    const previousEntry = entries.value[index] ?? 0
    const previousNotes = [...(notes.value[index] ?? [])]
    if (previousEntry === 0 && previousNotes.length === 0) return

    entries.value[index] = 0
    notes.value[index] = []
    undoStack.value.push({
      cellIndex: index,
      previousEntry,
      nextEntry: 0,
      previousNotes,
      nextNotes: [],
      isHint: false,
    })
    redoStack.value = []
    activeDigit.value = null
    await evaluateBoardState(true)
    persistSnapshot()
  }

  async function undo(): Promise<void> {
    if (completed.value || !activeSnapshot.value) return
    const move = undoStack.value.pop()
    if (!move) return
    if ((activeSnapshot.value.puzzle[move.cellIndex] ?? 0) !== 0) return

    entries.value[move.cellIndex] = move.previousEntry
    notes.value[move.cellIndex] = [...move.previousNotes]
    redoStack.value.push(move)
    selectedIndex.value = move.cellIndex
    activeDigit.value = move.previousEntry !== 0 ? move.previousEntry : null
    await evaluateBoardState(true)
    persistSnapshot()
  }

  async function redo(): Promise<void> {
    if (completed.value || !activeSnapshot.value) return
    const move = redoStack.value.pop()
    if (!move) return
    if ((activeSnapshot.value.puzzle[move.cellIndex] ?? 0) !== 0) return

    entries.value[move.cellIndex] = move.nextEntry
    notes.value[move.cellIndex] = [...move.nextNotes]
    undoStack.value.push(move)
    selectedIndex.value = move.cellIndex
    activeDigit.value = move.nextEntry !== 0 ? move.nextEntry : null
    await evaluateBoardState(true)
    persistSnapshot()
  }

  async function applyHint(): Promise<void> {
    if (completed.value || isGenerating.value || !activeSnapshot.value) return
    errorMessage.value = ''
    try {
      const variant =
        activeSnapshot.value.mode === 'sudoku-x' || activeSnapshot.value.mode === 'hyper'
          ? activeSnapshot.value.mode
          : undefined
      const hint = await requestClassicHint(
        activeSnapshot.value.puzzle,
        activeSnapshot.value.solution,
        entries.value,
        selectedIndex.value,
        variant,
      )
      if ((activeSnapshot.value.puzzle[hint.index] ?? 0) !== 0) return

      const previousEntry = entries.value[hint.index] ?? 0
      const previousNotes = [...(notes.value[hint.index] ?? [])]
      entries.value[hint.index] = hint.digit
      notes.value[hint.index] = []
      hintsUsed.value += 1
      undoStack.value.push({
        cellIndex: hint.index,
        previousEntry,
        nextEntry: hint.digit,
        previousNotes,
        nextNotes: [],
        isHint: true,
      })
      redoStack.value = []
      selectedIndex.value = hint.index
      activeDigit.value = hint.digit
      await evaluateBoardState(true)
      persistSnapshot()
    } catch (error) {
      errorMessage.value = toAppIpcError(error, 'Petunjuk gagal diterapkan.').message
    }
  }

  function toggleNotesMode(): void {
    notesMode.value = !notesMode.value
  }

  return {
    activeSnapshot,
    selectedDifficulty,
    entries,
    notes,
    selectedIndex,
    activeDigit,
    notesMode,
    elapsedSeconds,
    hintsUsed,
    completed,
    conflictingIndices,
    wrongIndices,
    isGenerating,
    isCancelling,
    isPausedByLifecycle,
    errorMessage,
    statusMessage,
    needsStorageReset,
    storageWarning,
    initialGrid,
    hasActiveGame,
    isUnfinishedGame,
    digitCounts,
    canUndo,
    canRedo,
    canErase,
    canHint,
    restoreActiveGame,
    hydrateSnapshot,
    resetCorruptGame,
    startNewGame,
    cancelCurrentGeneration,
    selectCell,
    inputDigit,
    eraseSelectedCell,
    undo,
    redo,
    applyHint,
    toggleNotesMode,
    persistSnapshot,
  }
}
