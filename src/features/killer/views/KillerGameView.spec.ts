import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { isTauri } from '@tauri-apps/api/core'
import { AppIpcError } from '../../../shared/api/ipcError'
import {
  cancelGeneration,
  evaluateClassicBoard,
  requestClassicHint,
} from '../../classic/api/classicGenerator'
import {
  deleteActiveGame,
  loadActiveGame,
  saveActiveGame,
} from '../../classic/api/gameStorage'
import { recordGameResult } from '../../timed/api/timedChallenge'
import { startKillerGame } from '../api/killerGenerator'
import KillerGameView from './KillerGameView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(true),
}))
vi.mock('../../classic/api/classicGenerator', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../classic/api/classicGenerator')>()
  return {
    ...actual,
    cancelGeneration: vi.fn<typeof cancelGeneration>(),
    evaluateClassicBoard: vi.fn<typeof evaluateClassicBoard>(),
    requestClassicHint: vi.fn<typeof requestClassicHint>(),
  }
})
vi.mock('../../classic/api/gameStorage', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../classic/api/gameStorage')>()
  return {
    ...actual,
    deleteActiveGame: vi.fn<typeof deleteActiveGame>(),
    loadActiveGame: vi.fn<typeof loadActiveGame>(),
    saveActiveGame: vi.fn<typeof saveActiveGame>(),
  }
})
vi.mock('../../timed/api/timedChallenge', () => ({
  recordGameResult: vi.fn<typeof recordGameResult>(),
}))
vi.mock('../api/killerGenerator', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../api/killerGenerator')>()
  return {
    ...actual,
    startKillerGame: vi.fn<typeof startKillerGame>(),
  }
})

const SOLUTION = Array.from(
  '534678912672195348198342567859761423426853791713924856961537284287419635345286179',
  Number,
)
const PUZZLE = Array.from(
  '530078912672195348198342567859761423426853791713924856961537284287419635345286179',
  Number,
)
const CAGES = [
  { targetSum: 12, cells: [0, 1, 2] },
  { targetSum: 13, cells: [3, 4] },
  ...Array.from({ length: 76 }, (_, idx) => ({
    targetSum: SOLUTION[idx + 5]!,
    cells: [idx + 5],
  })),
]

async function mountKillerView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/killer', component: KillerGameView }],
  })
  await router.push('/killer')
  await router.isReady()
  const wrapper = mount(KillerGameView, { global: { plugins: [router] } })
  await flushPromises()
  return wrapper
}

describe('KillerGameView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(loadActiveGame).mockResolvedValue(null)
    vi.mocked(saveActiveGame).mockResolvedValue()
    vi.mocked(deleteActiveGame).mockResolvedValue()
    vi.mocked(recordGameResult).mockResolvedValue()
    vi.mocked(cancelGeneration).mockResolvedValue(true)

    vi.mocked(startKillerGame).mockResolvedValue({
      puzzle: [...PUZZLE],
      solution: [...SOLUTION],
      cages: CAGES,
      seed: '555',
      generatorVersion: 4,
      fingerprint: '777',
      difficulty: 'easy',
      difficultyRating: 100,
      highestTechnique: 'single',
      ratingSteps: 5,
      attempts: 1,
    })

    vi.mocked(evaluateClassicBoard).mockImplementation(async (_puzzle, solution, entries) => {
      const isFull = !entries.includes(0)
      const isSolved = isFull && entries.every((val, idx) => val === solution[idx])
      const wrongCells =
        isFull && !isSolved
          ? entries.map((val, idx) => (val !== solution[idx] ? idx : -1)).filter((idx) => idx !== -1)
          : []
      return { conflictingCells: [], wrongCells, isFull, isSolved }
    })

    vi.mocked(requestClassicHint).mockImplementation(async (_puzzle, solution, entries) => {
      const emptyIdx = entries.findIndex((val) => val === 0)
      return { index: emptyIdx, digit: solution[emptyIdx]! }
    })
  })

  it('recovers corrupt killer snapshot without overwriting it with a new game', async () => {
    vi.mocked(loadActiveGame).mockRejectedValueOnce(
      new AppIpcError('STORAGE_CORRUPT_DATA', 'Snapshot Killer rusak.', { retryable: false }),
    )
    const wrapper = await mountKillerView()
    expect(startKillerGame).not.toHaveBeenCalled()
    expect(wrapper.get('[role="alert"]').text()).toContain('Snapshot Killer rusak.')
    await wrapper.get('.banner-action').trigger('click')
    await flushPromises()
    expect(deleteActiveGame).toHaveBeenCalledWith('killer')
  })

  it('shows Killer difficulty selection before generating a new board', async () => {
    const wrapper = await mountKillerView()

    expect(startKillerGame).not.toHaveBeenCalled()
    expect(wrapper.find('.sudoku-board').exists()).toBe(false)
    expect(wrapper.find('[aria-label="Pilih tingkat Killer"]').exists()).toBe(true)

    const mediumButton = wrapper.findAll('[aria-label="Pilih tingkat Killer"] button').find((button) => button.text().includes('Sedang'))!
    await mediumButton.trigger('click')
    await wrapper.get('.panel-card .primary-button').trigger('click')
    await flushPromises()

    expect(startKillerGame).toHaveBeenCalledWith('medium', 200, expect.any(String))
    expect(wrapper.find('.sudoku-board').exists()).toBe(true)
  })

  it('shows both resume option and difficulty picker when an unfinished killer game is saved', async () => {
    vi.mocked(loadActiveGame).mockResolvedValue({
      schemaVersion: 3,
      mode: 'killer',
      puzzleId: '777',
      seed: '555',
      generatorVersion: 3,
      fingerprint: '777',
      contentId: null,
      contentItemId: null,
      contentLevel: null,
      difficulty: 'medium',
      difficultyRating: 100,
      highestTechnique: 'cage_combination',
      dailyDate: null,
      timeLimitSeconds: null,
      remainingSeconds: null,
      timedOut: false,
      killerCages: CAGES,
      puzzle: [...PUZZLE],
      solution: [...SOLUTION],
      entries: [...PUZZLE],
      notes: Array.from({ length: 81 }, () => []),
      elapsedSeconds: 19,
      hintsUsed: 0,
      mistakes: 0,
      completed: false,
      abandoned: false,
      undoStack: [],
      redoStack: [],
    })

    const wrapper = await mountKillerView()

    expect(wrapper.find('.sudoku-board').exists()).toBe(false)
    expect(wrapper.get('.resume-card').text()).toContain('Killer · Sedang')
    expect(wrapper.find('[aria-label="Pilih tingkat Killer"]').exists()).toBe(true)

    await wrapper.get('.resume-card .primary-button').trigger('click')
    await flushPromises()

    expect(wrapper.find('.sudoku-board').exists()).toBe(true)
    expect(wrapper.get('.killer-header').text()).toContain('Sedang')
  })

  it('marks wrong full cells, supports hints/dismiss, and saves schemaVersion 3', async () => {
    const wrapper = await mountKillerView()
    await wrapper.get('.panel-card .primary-button').trigger('click')
    await flushPromises()
    expect(saveActiveGame).toHaveBeenCalledWith(expect.objectContaining({ schemaVersion: 3, mode: 'killer' }))

    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 6,"]').trigger('click')
    await wrapper.get('[data-cell-index="3"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 4,"]').trigger('click')
    await flushPromises()

    expect(wrapper.get('[data-cell-index="2"]').classes()).toContain('is-wrong')
    expect(wrapper.get('[data-cell-index="3"]').classes()).toContain('is-wrong')

    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.findAll('.tool-button').find((b) => b.text() === 'Hapus')!.trigger('click')
    await wrapper.get('[data-cell-index="3"]').trigger('click')
    await wrapper.findAll('.tool-button').find((b) => b.text() === 'Hapus')!.trigger('click')
    await flushPromises()

    for (let step = 0; step < 2; step++) {
      await wrapper.findAll('.tool-button').find((b) => b.text() === 'Petunjuk')!.trigger('click')
      const hintDialog = wrapper.findAll('dialog').find((d) => d.text().includes('Gunakan petunjuk?'))!
      hintDialog.element.returnValue = 'confirm'
      await hintDialog.trigger('close')
      await flushPromises()
    }

    expect(wrapper.get('.result-dialog').text()).toContain('Selamat, kamu berhasil!')
    expect(saveActiveGame).toHaveBeenLastCalledWith(expect.objectContaining({ schemaVersion: 3, completed: true }))
    expect(recordGameResult).toHaveBeenCalled()

    await wrapper.get('.result-dialog .secondary-button').trigger('click')
    await flushPromises()
    expect((wrapper.get('.result-dialog').element as HTMLDialogElement).hasAttribute('open')).toBe(false)
  })
})
