<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import NumberPad from '../../../shared/ui/NumberPad.vue'
import SudokuBoard from '../../../shared/ui/SudokuBoard.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import {
  cancelGeneration,
  createRandomSeed,
  generateClassicRatedPuzzle,
  type ClassicDifficulty,
} from '../api/classicGenerator'
import {
  generateKillerRatedPuzzle,
  type KillerDifficulty,
} from '../../killer/api/killerGenerator'
import { SNAPSHOT_SCHEMA_VERSION, deleteActiveGame, loadActiveGame, saveActiveGame } from '../api/gameStorage'
import type { ActiveGameSnapshot } from '../api/ActiveGameSnapshot'
import type { GeneratedPuzzleDto } from '../api/GeneratedPuzzleDto'
import type { RatedClassicPuzzleDto } from '../api/RatedClassicPuzzleDto'
import type { GeneratedKillerPuzzleDto } from '../../killer/api/GeneratedKillerPuzzleDto'
import type { RatedKillerPuzzleDto } from '../../killer/api/RatedKillerPuzzleDto'

const seed = ref('20261202')
const difficulty = ref<ClassicDifficulty>('easy')
const killerDifficulty = ref<KillerDifficulty>('easy')
const maxAttempts = ref(1000)
const killerMaxAttempts = ref(200)
const mode = ref<'classic' | 'killer'>('classic')
type ClassicPuzzleView = GeneratedPuzzleDto &
  Partial<
    Pick<
      RatedClassicPuzzleDto,
      'difficulty' | 'difficultyRating' | 'highestTechnique' | 'ratingSteps' | 'attempts'
    >
  >
const classicGenerated = ref<ClassicPuzzleView | null>(null)
type KillerPuzzleView = GeneratedKillerPuzzleDto &
  Partial<
    Pick<
      RatedKillerPuzzleDto,
      'difficulty' | 'difficultyRating' | 'highestTechnique' | 'ratingSteps' | 'attempts'
    >
  >
const killerGenerated = ref<KillerPuzzleView | null>(null)
const generated = computed(() =>
  mode.value === 'classic' ? classicGenerated.value : killerGenerated.value,
)
const grid = ref<number[]>([])
const classicEntries = ref<number[]>([])
const killerEntries = ref<number[]>([])
const selectedIndex = ref<number | null>(null)
const activeDigit = ref<number | null>(null)
const isGenerating = ref(false)
const isCancelling = ref(false)
const errorMessage = ref('')
const statusMessage = ref('')
const needsStorageReset = ref(false)
let generationRequestId: string | null = null
let saveQueue = Promise.resolve()

const initialGrid = computed(() => generated.value?.puzzle ?? [])
const digitCounts = computed(() =>
  Array.from({ length: 10 }, (_, digit) =>
    grid.value.reduce((count, value) => count + Number(value === digit), 0),
  ),
)

function currentSnapshot(): ActiveGameSnapshot | null {
  const classic = classicGenerated.value
  if (mode.value !== 'classic' || !classic) return null

  return {
    schemaVersion: SNAPSHOT_SCHEMA_VERSION,
    mode: 'classic',
    puzzleId: classic.fingerprint,
    seed: classic.seed,
    generatorVersion: classic.generatorVersion,
    fingerprint: classic.fingerprint,
    difficulty: classic.difficulty ?? difficulty.value,
    difficultyRating: classic.difficultyRating ?? 0,
    highestTechnique: classic.highestTechnique ?? 'naked_single',
    dailyDate: null,
    timeLimitSeconds: null,
    remainingSeconds: null,
    timedOut: false,
    killerCages: [],
    contentId: null,
    contentItemId: null,
    contentLevel: null,
    puzzle: classic.puzzle,
    solution: classic.solution,
    entries: [...grid.value],
    notes: Array.from({ length: 81 }, () => []),
    elapsedSeconds: 0,
    hintsUsed: 0,
    mistakes: 0,
    completed: false,
    abandoned: false,
    undoStack: [],
    redoStack: [],
  }
}

function selectMode(nextMode: 'classic' | 'killer') {
  if (isGenerating.value || mode.value === nextMode) return
  if (generated.value) {
    const currentEntries = mode.value === 'classic' ? classicEntries : killerEntries
    currentEntries.value = [...grid.value]
  }

  mode.value = nextMode
  const nextEntries = nextMode === 'classic' ? classicEntries.value : killerEntries.value
  grid.value = nextEntries.length
    ? [...nextEntries]
    : generated.value
      ? [...generated.value.puzzle]
      : []
  selectedIndex.value = null
  activeDigit.value = null
  errorMessage.value = ''
  statusMessage.value = ''
}

function cellLabel(cell: number): string {
  return `${Math.floor(cell / 9) + 1}:${(cell % 9) + 1}`
}

function persistCurrentGame() {
  const snapshot = currentSnapshot()
  if (!snapshot || !isTauri()) return

  const save = () => saveActiveGame(snapshot)
  saveQueue = saveQueue.then(save, save)
  void saveQueue.then(
    () => {
      statusMessage.value = 'Progres tersimpan di perangkat ini.'
      errorMessage.value = ''
      needsStorageReset.value = false
    },
    (error: unknown) => {
      const appError = toAppIpcError(error, 'Progres gagal disimpan di perangkat ini.')
      errorMessage.value = appError.message
    },
  )
}

async function resetCorruptStorage() {
  errorMessage.value = ''
  try {
    await deleteActiveGame('classic')
    needsStorageReset.value = false
    statusMessage.value = 'Data permainan Classic lokal yang bermasalah sudah dihapus.'
  } catch (error) {
    const appError = toAppIpcError(error, 'Data permainan lokal gagal dihapus.')
    errorMessage.value = appError.message
  }
}

async function useRandomSeed() {
  errorMessage.value = ''
  try {
    seed.value = await createRandomSeed()
    statusMessage.value = 'Seed acak aman dibuat dari sumber perangkat.'
  } catch (error) {
    errorMessage.value = toAppIpcError(error, 'Seed acak perangkat gagal dibuat.').message
  }
}

async function createPuzzle() {
  errorMessage.value = ''
  statusMessage.value = ''

  if (!/^\d+$/.test(seed.value)) {
    errorMessage.value = 'Seed harus berupa bilangan bulat non-negatif.'
    return
  }
  const attemptLimit = mode.value === 'classic' ? maxAttempts.value : killerMaxAttempts.value
  if (!Number.isInteger(attemptLimit) || attemptLimit < 1 || attemptLimit > 1000) {
    errorMessage.value = 'Batas percobaan harus berada di antara 1 dan 1.000.'
    return
  }

  isGenerating.value = true
  const requestId = crypto.randomUUID()
  generationRequestId = requestId
  try {
    if (mode.value === 'classic') {
      const result = await generateClassicRatedPuzzle(
        seed.value,
        difficulty.value,
        maxAttempts.value,
        requestId,
      )
      classicGenerated.value = result
      grid.value = [...result.puzzle]
      classicEntries.value = [...result.puzzle]
      statusMessage.value = `Puzzle ${result.difficulty} valid dibuat dalam ${result.attempts} percobaan.`
      persistCurrentGame()
    } else {
      const result = await generateKillerRatedPuzzle(
        seed.value,
        killerDifficulty.value,
        attemptLimit,
        requestId,
      )
      killerGenerated.value = result
      grid.value = [...result.puzzle]
      killerEntries.value = [...result.puzzle]
      statusMessage.value = `Puzzle Killer valid dibuat dengan ${result.cages.length} kandang dan solusi unik.`
    }
    selectedIndex.value = null
    activeDigit.value = null
  } catch (error) {
    const appError = toAppIpcError(
      error,
      'Generator gagal membuat puzzle. Silakan coba lagi.',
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

async function cancelCurrentGeneration() {
  const requestId = generationRequestId
  if (!requestId || isCancelling.value) return

  isCancelling.value = true
  errorMessage.value = ''
  try {
    const cancelled = await cancelGeneration(requestId)
    if (!cancelled) {
      statusMessage.value = 'Generasi sudah selesai sebelum pembatalan diproses.'
      isCancelling.value = false
    } else {
      statusMessage.value = 'Pembatalan diminta; menunggu operasi berhenti dengan aman.'
    }
  } catch (error) {
    isCancelling.value = false
    errorMessage.value = toAppIpcError(error, 'Permintaan pembatalan gagal dikirim.').message
  }
}

function chooseCell(index: number) {
  selectedIndex.value = index
  activeDigit.value = grid.value[index] ? grid.value[index]! : activeDigit.value
}

function chooseDigit(digit: number) {
  activeDigit.value = digit
  if (selectedIndex.value === null || !generated.value) return
  if ((generated.value.puzzle[selectedIndex.value] ?? 0) !== 0) return

  grid.value[selectedIndex.value] = digit
  persistCurrentGame()
}

function clearCell() {
  if (selectedIndex.value === null || !generated.value) return
  if ((generated.value.puzzle[selectedIndex.value] ?? 0) !== 0) return

  grid.value[selectedIndex.value] = 0
  persistCurrentGame()
}

onMounted(async () => {
  if (!isTauri()) return
  try {
    const snapshot = await loadActiveGame('classic')
    if (!snapshot) return

    classicGenerated.value = {
      puzzle: snapshot.puzzle,
      solution: snapshot.solution,
      seed: snapshot.seed,
      generatorVersion: snapshot.generatorVersion,
      fingerprint: snapshot.fingerprint,
    }
    grid.value = [...snapshot.entries]
    classicEntries.value = [...snapshot.entries]
    statusMessage.value = 'Progres tersimpan dipulihkan dari perangkat ini.'
  } catch (error) {
    const appError = toAppIpcError(error, 'Progres lokal gagal dipulihkan.')
    errorMessage.value = appError.message
    needsStorageReset.value =
      appError.code === 'STORAGE_CORRUPT_DATA' ||
      appError.code === 'STORAGE_UNSUPPORTED_SCHEMA'
  }
})
</script>

<template>
  <div class="lab-page">
    <section class="intro">
      <p class="eyebrow">TAHAP 0 · PEMBUKTIAN GENERATOR</p>
      <h2>Ruang uji {{ mode === 'classic' ? 'Classic' : 'Killer' }}.</h2>
      <p>
        Laboratorium internal untuk menguji rating teknik, solusi unik, seed reproduksi, dan input
        papan.
      </p>
    </section>

    <div class="mode-switch" role="group" aria-label="Pilih mode generator">
      <button
        type="button"
        :disabled="isGenerating"
        :aria-pressed="mode === 'classic'"
        @click="selectMode('classic')"
      >
        Classic
      </button>
      <button
        type="button"
        :disabled="isGenerating"
        :aria-pressed="mode === 'killer'"
        @click="selectMode('killer')"
      >
        Killer
      </button>
    </div>

    <section class="workspace" :aria-label="`Laboratorium generator ${mode}`">
      <div class="controls-panel">
        <div class="section-heading">
          <div>
            <p class="eyebrow">GENERATOR LOKAL</p>
            <h3>Puzzle {{ mode === 'classic' ? 'Classic' : 'Killer' }}</h3>
          </div>
          <span class="version-tag">v1</span>
        </div>

        <label class="field-label" for="seed-input">Seed reproduksi</label>
        <input id="seed-input" v-model="seed" inputmode="numeric" autocomplete="off" />
        <button
          class="text-button seed-button"
          type="button"
          :disabled="isGenerating"
          @click="useRandomSeed"
        >
          Buat seed acak perangkat
        </button>

        <template v-if="mode === 'classic'">
          <label class="field-label" for="classic-difficulty">Tingkat Classic</label>
          <select id="classic-difficulty" v-model="difficulty">
            <option value="easy">Mudah</option>
            <option value="medium">Sedang</option>
            <option value="hard">Sulit</option>
            <option value="expert">Ahli</option>
            <option value="master">Master</option>
            <option value="extreme">Ekstrem</option>
          </select>
          <label class="field-label" for="max-attempts">Batas percobaan rating</label>
          <input
            id="max-attempts"
            v-model.number="maxAttempts"
            type="number"
            min="1"
            max="1000"
          />
          <p class="field-hint">
            Jika rating tidak tercapai, generator melaporkan gagal tanpa menurunkan tingkat.
          </p>
        </template>
        <template v-else>
          <label class="field-label" for="killer-difficulty">Tingkat Killer</label>
          <select id="killer-difficulty" v-model="killerDifficulty">
            <option value="easy">Mudah</option>
            <option value="medium">Sedang</option>
            <option value="hard">Sulit</option>
            <option value="expert">Ahli</option>
          </select>
          <label class="field-label" for="killer-max-attempts">Batas percobaan rating</label>
          <input
            id="killer-max-attempts"
            v-model.number="killerMaxAttempts"
            type="number"
            min="1"
            max="1000"
          />
          <p class="field-hint">
            Rating memakai kombinasi kandang serta teknik Classic; tingkat tidak diturunkan diam-diam.
          </p>
        </template>

        <button class="primary-button" type="button" :disabled="isGenerating" @click="createPuzzle">
          {{
            isGenerating
              ? 'Membuat puzzle…'
              : generated
                ? 'Buat puzzle lagi'
                : 'Buat puzzle uji'
          }}
        </button>
        <button
          v-if="isGenerating"
          class="cancel-button"
          type="button"
          :disabled="isCancelling"
          @click="cancelCurrentGeneration"
        >
          {{ isCancelling ? 'Membatalkan…' : 'Batalkan generasi' }}
        </button>

        <p v-if="errorMessage" class="notice notice-error" role="alert">{{ errorMessage }}</p>
        <button
          v-if="needsStorageReset"
          class="cancel-button"
          type="button"
          @click="resetCorruptStorage"
        >
          Hapus data rusak &amp; mulai ulang
        </button>
        <p v-else-if="statusMessage" class="notice notice-success" role="status">
          {{ statusMessage }}
        </p>

        <div v-if="generated" class="metadata">
          <div>
            <span>Seed</span>
            <strong>{{ generated.seed }}</strong>
          </div>
          <div v-if="mode === 'classic' && classicGenerated">
            <span>Fingerprint</span>
            <strong>{{ classicGenerated.fingerprint }}</strong>
          </div>
          <div v-if="mode === 'killer' && killerGenerated">
            <span>Jumlah kandang</span>
            <strong>{{ killerGenerated.cages.length }}</strong>
          </div>
          <div v-if="mode === 'classic' && classicGenerated?.difficulty">
            <span>Rating · teknik</span>
            <strong>{{ classicGenerated.difficulty }} · {{ classicGenerated.highestTechnique }}</strong>
          </div>
          <div v-if="mode === 'classic' && classicGenerated?.difficultyRating">
            <span>Skor rating · percobaan</span>
            <strong>{{ classicGenerated.difficultyRating }} · {{ classicGenerated.attempts }}</strong>
          </div>
          <div v-if="mode === 'killer' && killerGenerated?.difficulty">
            <span>Rating · teknik</span>
            <strong>{{ killerGenerated.difficulty }} · {{ killerGenerated.highestTechnique }}</strong>
          </div>
          <div v-if="mode === 'killer' && killerGenerated?.difficultyRating">
            <span>Skor rating · percobaan</span>
            <strong>{{ killerGenerated.difficultyRating }} · {{ killerGenerated.attempts }}</strong>
          </div>
          <div>
            <span>Generator</span>
            <strong>v{{ generated.generatorVersion }}</strong>
          </div>
        </div>
        <details
          v-if="mode === 'killer' && killerGenerated"
          class="cage-details"
        >
          <summary>Lihat target dan lokasi kandang</summary>
          <ol class="cage-list">
            <li v-for="(cage, index) in killerGenerated.cages" :key="index">
              <strong>{{ cage.targetSum }}</strong>
              <span>{{ cage.cells.map((cell) => cellLabel(cell)).join(', ') }}</span>
            </li>
          </ol>
        </details>
      </div>

      <div class="board-panel">
        <div class="board-heading">
          <div>
            <p class="eyebrow">PAPAN INPUT</p>
            <h3>{{ generated ? 'Pilih sel kosong' : 'Belum ada puzzle' }}</h3>
          </div>
          <button
            class="text-button"
            type="button"
            :disabled="selectedIndex === null"
            @click="clearCell"
          >
            Hapus sel
          </button>
        </div>

        <SudokuBoard
          :grid="grid.length ? grid : Array(81).fill(0)"
          :initial-grid="initialGrid"
          :selected-index="selectedIndex"
          :active-digit="activeDigit"
          :disabled="!generated"
          @select="chooseCell"
        />

        <NumberPad
          :counts="digitCounts"
          :active-digit="activeDigit"
          :disabled="!generated"
          @choose="chooseDigit"
        />

        <p class="board-help">
          {{
            generated
              ? 'Klik sel kosong, lalu pilih angka. Panah keyboard memindahkan pilihan.'
              : 'Buat puzzle untuk mengaktifkan papan dan keypad.'
          }}
        </p>
      </div>
    </section>
  </div>
</template>

<style scoped>
.lab-page {
  width: 100%;
}

.section-heading,
.board-heading,
.metadata > div {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.intro h2,
.section-heading h3,
.board-heading h3 {
  margin: 0;
  color: var(--color-ink);
}

.eyebrow {
  margin: 0 0 0.25rem;
  color: var(--color-ink-muted);
  font-size: 0.68rem;
  font-weight: 750;
  letter-spacing: 0.12em;
}

.version-tag {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.42rem 0.7rem;
  border: 1px solid var(--color-line);
  border-radius: 99px;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
}

.intro {
  max-width: 45rem;
  margin-bottom: 2rem;
}

.intro h2 {
  margin-bottom: 0.6rem;
  font-size: clamp(1.75rem, 4vw, 2.55rem);
  letter-spacing: -0.045em;
}

.intro > p:last-child {
  max-width: 42rem;
  margin: 0;
  color: var(--color-ink-muted);
  line-height: 1.65;
}

.mode-switch {
  display: inline-flex;
  gap: 0.25rem;
  margin-bottom: 1rem;
  padding: 0.25rem;
  border: 1px solid var(--color-line);
  border-radius: 0.75rem;
  background: var(--color-surface);
}

.mode-switch button {
  min-width: 6rem;
  min-height: 2.4rem;
  padding: 0.4rem 0.8rem;
  border: 0;
  border-radius: 0.5rem;
  background: transparent;
  color: var(--color-ink-muted);
  font-weight: 650;
}

.mode-switch button[aria-pressed='true'] {
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.mode-switch button:disabled {
  cursor: wait;
  opacity: 0.6;
}

.workspace {
  display: grid;
  grid-template-columns: minmax(15rem, 0.78fr) minmax(20rem, 1.22fr);
  align-items: start;
  gap: clamp(1rem, 3vw, 1.75rem);
}

.controls-panel,
.board-panel {
  min-width: 0;
  padding: clamp(1rem, 2.7vw, 1.55rem);
  border: 1px solid var(--color-line);
  border-radius: 1.15rem;
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.section-heading,
.board-heading {
  margin-bottom: 1.35rem;
}

.section-heading h3,
.board-heading h3 {
  font-size: 1.05rem;
}

.version-tag {
  padding: 0.25rem 0.55rem;
  font-size: 0.72rem;
}

.field-label {
  display: block;
  margin: 1rem 0 0.4rem;
  color: var(--color-ink);
  font-size: 0.84rem;
  font-weight: 650;
}

.controls-panel input {
  width: 100%;
  min-height: 2.75rem;
  padding: 0.65rem 0.75rem;
  border: 1px solid var(--color-line);
  border-radius: 0.6rem;
  background: var(--color-canvas);
  color: var(--color-ink);
}

.field-hint,
.board-help {
  margin: 0.45rem 0 0;
  color: var(--color-ink-muted);
  font-size: 0.76rem;
  line-height: 1.5;
}

.primary-button {
  width: 100%;
  min-height: 2.9rem;
  margin-top: 1.3rem;
  border: 0;
  border-radius: 0.65rem;
  background: var(--color-accent);
  color: #ffffff;
  font-weight: 700;
}

.primary-button:hover:not(:disabled) {
  filter: brightness(1.07);
}

.primary-button:disabled {
  cursor: wait;
  opacity: 0.7;
}

.cancel-button {
  width: 100%;
  min-height: 2.7rem;
  margin-top: 0.55rem;
  border: 1px solid var(--color-line);
  border-radius: 0.65rem;
  background: var(--color-surface);
  color: var(--color-ink);
  font-weight: 650;
}

.cancel-button:disabled {
  cursor: wait;
  opacity: 0.6;
}

.notice {
  margin: 0.85rem 0 0;
  padding: 0.7rem 0.8rem;
  border-radius: 0.6rem;
  font-size: 0.8rem;
  line-height: 1.45;
}

.notice-error {
  background: color-mix(in srgb, var(--color-warning) 12%, var(--color-surface));
  color: var(--color-warning);
}

.notice-success {
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.metadata {
  display: grid;
  gap: 0.75rem;
  margin-top: 1.25rem;
  padding-top: 1rem;
  border-top: 1px solid var(--color-line);
}

.metadata > div {
  align-items: flex-start;
  gap: 1rem;
  font-size: 0.75rem;
}

.metadata span {
  flex: 0 0 auto;
  color: var(--color-ink-muted);
}

.metadata strong {
  overflow-wrap: anywhere;
  color: var(--color-ink);
  font-weight: 650;
  text-align: right;
}

.cage-details {
  width: 100%;
  margin-top: 1rem;
  border-top: 1px solid var(--color-line);
  color: var(--color-ink-muted);
  font-size: 0.8rem;
}

.cage-details summary {
  padding: 0.8rem 0;
  cursor: pointer;
  font-weight: 650;
}

.cage-list {
  display: grid;
  max-height: 18rem;
  gap: 0.45rem;
  overflow: auto;
  margin: 0;
  padding: 0 0 0 1.5rem;
}

.cage-list li {
  padding-left: 0.25rem;
}

.cage-list strong {
  display: inline-block;
  min-width: 2rem;
  color: var(--color-ink);
}

.cage-list span {
  color: var(--color-ink-muted);
}

.board-panel {
  display: flex;
  flex-direction: column;
  align-items: center;
}

.board-panel > .number-pad {
  margin-top: 0.75rem;
}

.board-heading {
  width: 100%;
}

.text-button {
  padding: 0.45rem 0;
  border: 0;
  background: transparent;
  color: var(--color-accent);
  font-size: 0.8rem;
  font-weight: 650;
}

.text-button:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

.seed-button {
  margin-top: 0.3rem;
}

.board-help {
  width: 100%;
  margin-top: 0.85rem;
}

@media (max-width: 760px) {
  .workspace {
    grid-template-columns: minmax(0, 1fr);
  }

  .board-panel {
    grid-row: 1;
  }
}

@media (max-width: 400px) {
  .controls-panel,
  .board-panel {
    padding: 0.75rem;
    border-radius: 0.85rem;
  }
}
</style>
