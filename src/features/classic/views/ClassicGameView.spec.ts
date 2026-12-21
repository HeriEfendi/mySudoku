import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { isTauri } from '@tauri-apps/api/core'
import { AppIpcError } from '../../../shared/api/ipcError'
import { recordGameResult } from '../../timed/api/timedChallenge'
import { loadContentProgress, saveContentProgress } from '../../../shared/api/contentProgress'
import { CITY_STORIES } from '../../cityAdventure/api/cityStories'
import { createEmptyCityCampaign } from '../../cityAdventure/api/cityCampaign'
import { CITY_CAMPAIGN_PROGRESS_ID } from '../../cityAdventure/api/cityCampaign'
import { createTournamentProgress, TOURNAMENT_PROGRESS_ID } from '../../tournament/api/tournament'
import {
  cancelGeneration,
  evaluateClassicBoard,
  generateClassicRatedPuzzle,
  requestClassicHint,
  startClassicGame,
  startVariantGame,
} from '../api/classicGenerator'
import {
  deleteActiveGame,
  loadActiveGame,
  recordClassicCompletion,
  saveActiveGame,
} from '../api/gameStorage'
import ClassicGameView from './ClassicGameView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(true),
}))
vi.mock('../api/classicGenerator', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../api/classicGenerator')>()
  return {
    ...actual,
    cancelGeneration: vi.fn<typeof cancelGeneration>(),
    evaluateClassicBoard: vi.fn<typeof evaluateClassicBoard>(),
    generateClassicRatedPuzzle: vi.fn<typeof generateClassicRatedPuzzle>(),
    requestClassicHint: vi.fn<typeof requestClassicHint>(),
    startClassicGame: vi.fn<typeof startClassicGame>(),
    startVariantGame: vi.fn<typeof startVariantGame>(),
  }
})
vi.mock('../api/gameStorage', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../api/gameStorage')>()
  return {
    ...actual,
    deleteActiveGame: vi.fn<typeof deleteActiveGame>(),
    loadActiveGame: vi.fn<typeof loadActiveGame>(),
    recordClassicCompletion: vi.fn<typeof recordClassicCompletion>(),
    saveActiveGame: vi.fn<typeof saveActiveGame>(),
  }
})
vi.mock('../../timed/api/timedChallenge', () => ({ recordGameResult: vi.fn<typeof recordGameResult>() }))
vi.mock('../../../shared/api/contentProgress', () => ({
  loadContentProgress: vi.fn<typeof loadContentProgress>(),
  saveContentProgress: vi.fn<typeof saveContentProgress>(),
}))

const SOLUTION = Array.from(
  '534678912672195348198342567859761423426853791713924856961537284287419635345286179',
  Number,
)
// Cell 0 is locked given (5), cell 1 is locked given (3), cell 2 is editable empty (solution 4), cell 3 is editable empty (solution 6)
const PUZZLE = Array.from(
  '530078912672195348198342567859761423426853791713924856961537284287419635345286179',
  Number,
)

async function mountClassicView(query = {}) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: { template: '<div />' } },
      { path: '/classic', component: ClassicGameView },
    ],
  })
  await router.push({ path: '/classic', query })
  await router.isReady()

  const wrapper = mount(ClassicGameView, {
    global: {
      plugins: [router],
    },
  })
  await flushPromises()
  return wrapper
}

describe('ClassicGameView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(loadActiveGame).mockResolvedValue(null)
    vi.mocked(saveActiveGame).mockResolvedValue()
    vi.mocked(deleteActiveGame).mockResolvedValue()
    vi.mocked(recordClassicCompletion).mockResolvedValue()
    vi.mocked(loadContentProgress).mockResolvedValue({ completedLevels: [] })
    vi.mocked(saveContentProgress).mockResolvedValue()
    vi.mocked(cancelGeneration).mockResolvedValue(true)

    vi.mocked(startClassicGame).mockResolvedValue({
      puzzle: [...PUZZLE],
      solution: [...SOLUTION],
      seed: '101',
      generatorVersion: 4,
      fingerprint: '9999',
      difficulty: 'easy',
      difficultyRating: 120,
      highestTechnique: 'naked_single',
      ratingSteps: 10,
      attempts: 1,
    })
    vi.mocked(startVariantGame).mockResolvedValue({
      puzzle: [...PUZZLE],
      solution: [...SOLUTION],
      seed: '202',
      generatorVersion: 1,
      fingerprint: '8888',
      difficulty: 'hard',
      difficultyRating: 180,
      highestTechnique: 'x_wing',
      ratingSteps: 14,
      attempts: 3,
    })
    vi.mocked(generateClassicRatedPuzzle).mockResolvedValue({
      puzzle: [...PUZZLE], solution: [...SOLUTION], seed: '101', generatorVersion: 4,
      fingerprint: '9999', difficulty: 'easy', difficultyRating: 120,
      highestTechnique: 'naked_single', ratingSteps: 10, attempts: 1,
    })

    vi.mocked(evaluateClassicBoard).mockImplementation(async (puzzle, solution, entries) => {
      const conflictingCells: number[] = []
      if (entries[2] === 5) conflictingCells.push(0, 2)
      const isFull = !entries.includes(0)
      const isSolved = isFull && entries.every((val, idx) => val === solution[idx])
      const wrongCells =
        isFull && !isSolved
          ? entries
              .map((val, idx) => (val !== solution[idx] ? idx : -1))
              .filter((idx) => idx !== -1)
          : []
      void puzzle
      return { conflictingCells, wrongCells, isFull, isSolved }
    })

    vi.mocked(requestClassicHint).mockImplementation(async (_puzzle, solution, entries) => {
      const emptyIdx = entries.findIndex((val) => val === 0)
      return { index: emptyIdx, digit: solution[emptyIdx]! }
    })
  })

  it('starts a game, locks givens, highlights on keypad without cell, and updates counts', async () => {
    const puzzleWithOpenFiveAndNine = [...PUZZLE]
    puzzleWithOpenFiveAndNine[13] = 0
    puzzleWithOpenFiveAndNine[14] = 0
    vi.mocked(startClassicGame).mockResolvedValueOnce({
      puzzle: puzzleWithOpenFiveAndNine,
      solution: [...SOLUTION],
      seed: '101',
      generatorVersion: 4,
      fingerprint: '9999',
      difficulty: 'easy',
      difficultyRating: 120,
      highestTechnique: 'naked_single',
      ratingSteps: 10,
      attempts: 1,
    })

    const wrapper = await mountClassicView()

    await wrapper.get('.side-panel .primary-button').trigger('click')
    await flushPromises()

    expect(startClassicGame).toHaveBeenCalledWith('easy', 1000, expect.any(String), undefined)

    // Selecting locked cell 0 and clicking digit 9 only highlights 9 without overwriting cell 0
    await wrapper.get('[data-cell-index="0"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 9,"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="0"]').text()).toBe('5')
    expect(wrapper.findAll('.is-match')).toHaveLength(8)

    // Selecting editable cell 2 and entering conflicting 5 marks conflicts without deleting entry
    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 5,"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="2"]').text()).toContain('5')
    expect(wrapper.get('[data-cell-index="2"]').classes()).toContain('is-conflicting')

    // Erasing cell 2 clears it
    await wrapper.findAll('.tool-button').find((b) => b.text() === 'Hapus')!.trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="2"]').text()).toBe('')
  })

  it('disables a keypad digit when 9 instances exist on the board and allows erasing back below 9', async () => {
    const wrapper = await mountClassicView()
    await wrapper.get('.side-panel .primary-button').trigger('click')
    await flushPromises()

    expect(wrapper.get('[aria-label^="Angka 5,"]').attributes('disabled')).toBeDefined()
    expect(wrapper.get('[aria-label^="Angka 4,"]').attributes('disabled')).toBeUndefined()

    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 4,"]').trigger('click')
    await flushPromises()

    const fourButton = wrapper.get('[aria-label^="Angka 4,"]')
    expect(fourButton.attributes('disabled')).toBeDefined()
    expect(fourButton.attributes('aria-label')).toContain('9 terisi, kuota penuh')

    await wrapper.findAll('.tool-button').find((b) => b.text() === 'Hapus')!.trigger('click')
    await flushPromises()

    expect(wrapper.get('[data-cell-index="2"]').text()).toBe('')
    expect(wrapper.get('[aria-label^="Angka 4,"]').attributes('disabled')).toBeUndefined()
  })

  it('supports candidate notes, clearing notes on answer, and undo/redo order', async () => {
    const wrapper = await mountClassicView()
    await wrapper.get('.side-panel .primary-button').trigger('click')
    await flushPromises()

    await wrapper.get('[data-cell-index="2"]').trigger('click')
    const notesBtn = wrapper.findAll('.tool-button').find((b) => b.text().includes('Catatan'))!
    await notesBtn.trigger('click')
    expect(notesBtn.attributes('aria-pressed')).toBe('true')

    // Add notes 4 and 6
    await wrapper.get('[aria-label^="Angka 4,"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 6,"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="2"]').attributes('aria-label')).toContain('catatan 4 6')

    // Toggle Catatan off and enter answer 4 -> clears notes
    await notesBtn.trigger('click')
    await wrapper.get('[aria-label^="Angka 4,"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="2"]').attributes('aria-label')).toContain('angka 4')

    // Undo restores notes [4, 6]
    const undoBtn = wrapper.findAll('.tool-button').find((b) => b.text() === 'Urungkan')!
    const redoBtn = wrapper.findAll('.tool-button').find((b) => b.text() === 'Ulangi')!
    await undoBtn.trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="2"]').attributes('aria-label')).toContain('catatan 4 6')

    // Redo restores answer 4
    await redoBtn.trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="2"]').attributes('aria-label')).toContain('angka 4')
  })

  it('confirms hint, marks wrong full board without completing, and completes on exact solution', async () => {
    const wrapper = await mountClassicView()
    await wrapper.get('.side-panel .primary-button').trigger('click')
    await flushPromises()

    // Enter wrong digit 6 in cell 2
    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 6,"]').trigger('click')
    await flushPromises()

    // Fill cell 3 with wrong digit 4 -> board is full but wrong!
    await wrapper.get('[data-cell-index="3"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 4,"]').trigger('click')
    await flushPromises()

    expect(wrapper.find('.completion-card').exists()).toBe(false)
    expect(wrapper.get('[data-cell-index="2"]').classes()).toContain('is-wrong')
    expect(wrapper.get('[data-cell-index="3"]').classes()).toContain('is-wrong')

    // Erase cell 2 & cell 3, then use Hint twice (with confirmation) to solve
    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.findAll('.tool-button').find((b) => b.text() === 'Hapus')!.trigger('click')
    await wrapper.get('[data-cell-index="3"]').trigger('click')
    await wrapper.findAll('.tool-button').find((b) => b.text() === 'Hapus')!.trigger('click')
    await flushPromises()

    for (let step = 0; step < 2; step++) {
      await wrapper.findAll('.tool-button').find((b) => b.text() === 'Petunjuk')!.trigger('click')
      const dialog = wrapper.findAll('dialog')[0]!.element as HTMLDialogElement
      dialog.returnValue = 'confirm'
      await wrapper.findAll('dialog')[0]!.trigger('close')
      await flushPromises()
    }

    expect(wrapper.find('.completion-card').exists()).toBe(true)
    expect(wrapper.get('.result-dialog').text()).toContain('Selamat, kamu berhasil!')
    expect(wrapper.find('.result-dialog svg').exists()).toBe(true)
    expect(wrapper.get('.hint-counter').text()).toContain('2')
    expect(recordClassicCompletion).toHaveBeenCalledWith('easy', expect.any(Number), 2)
    expect(wrapper.get('[data-cell-index="2"]').attributes('disabled')).toBeDefined()
    expect(saveActiveGame).toHaveBeenCalledWith(expect.objectContaining({ schemaVersion: 3 }))
    await wrapper.get('.result-dialog .secondary-button').trigger('click')
    await flushPromises()
    expect((wrapper.get('.result-dialog').element as HTMLDialogElement).hasAttribute('open')).toBe(false)

    await wrapper.get('.completion-card .primary-button').trigger('click')
    await flushPromises()
    expect(startClassicGame).toHaveBeenCalledTimes(2)
    expect(startClassicGame).toHaveBeenLastCalledWith('easy', 1000, expect.any(String), undefined)
  })

  it('recovers corrupt storage and keeps new-game options out of active gameplay', async () => {
    vi.mocked(loadActiveGame).mockRejectedValueOnce(
      new AppIpcError('STORAGE_CORRUPT_DATA', 'Snapshot permainan lokal rusak.', {
        retryable: false,
      }),
    )
    const wrapper = await mountClassicView()

    expect(wrapper.get('[role="alert"]').text()).toContain('Snapshot permainan lokal rusak.')
    await wrapper.get('.banner-action').trigger('click')
    await flushPromises()
    expect(deleteActiveGame).toHaveBeenCalledWith('classic')

    // Start a game; the new-game panel stays out of the active gameplay screen.
    await wrapper.get('.side-panel .primary-button').trigger('click')
    await flushPromises()
    expect(startClassicGame).toHaveBeenCalledTimes(1)
    expect(wrapper.find('.side-panel .primary-button').exists()).toBe(false)
    expect(wrapper.find('[aria-label="Menyerah dari permainan"]').exists()).toBe(true)
  })

  it('confirms surrender, persists an ended snapshot, and does not record a win or timeout', async () => {
    const wrapper = await mountClassicView()
    await wrapper.get('.side-panel .primary-button').trigger('click')
    await flushPromises()

    await wrapper.get('[aria-label="Menyerah dari permainan"]').trigger('click')
    const surrenderDialog = wrapper.findAll('dialog').find((dialog) => dialog.text().includes('Menyerah dari permainan'))!
    expect(surrenderDialog.text()).toContain('🏳️')
    surrenderDialog.element.returnValue = 'cancel'
    await surrenderDialog.trigger('close')
    await flushPromises()
    expect(wrapper.get('[data-cell-index="2"]').attributes('disabled')).toBeUndefined()

    await wrapper.get('[aria-label="Menyerah dari permainan"]').trigger('click')
    const confirmation = wrapper.findAll('dialog').find((dialog) => dialog.text().includes('Menyerah dari permainan'))!
    confirmation.element.returnValue = 'confirm'
    await confirmation.trigger('close')
    await flushPromises()

    expect(wrapper.get('.result-dialog').text()).toContain('Permainan dihentikan')
    expect(wrapper.get('[data-cell-index="2"]').attributes('disabled')).toBeDefined()
    expect(saveActiveGame).toHaveBeenCalledWith(expect.objectContaining({ completed: true, timedOut: false }))
    expect(recordClassicCompletion).not.toHaveBeenCalled()
    expect(recordGameResult).not.toHaveBeenCalled()
  })

  it('records a completed Petualangan Kota level and unlockable image progress locally', async () => {
    const campaign = createEmptyCityCampaign(CITY_STORIES, 19)
    vi.mocked(loadContentProgress).mockResolvedValueOnce(campaign)
    const cityId = campaign.assignment.cityOrder[0]!
    const wrapper = await mountClassicView({ contentId: CITY_CAMPAIGN_PROGRESS_ID, contentItemId: cityId, contentLevel: '1', seed: '42', start: '1', difficulty: 'easy' })
    await flushPromises()
    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 4,"]').trigger('click')
    await wrapper.get('[data-cell-index="3"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 6,"]').trigger('click')
    await flushPromises()
    expect(saveContentProgress).toHaveBeenCalledWith(CITY_CAMPAIGN_PROGRESS_ID, expect.objectContaining({
      completedLevelsByCity: expect.objectContaining({ [cityId]: [1] }),
    }))
  })

  it('saves the solved round score into the local tournament result', async () => {
    const run = createTournamentProgress('77', 'easy')
    vi.mocked(loadContentProgress).mockResolvedValueOnce(run)
    const wrapper = await mountClassicView({ contentId: TOURNAMENT_PROGRESS_ID, contentItemId: run.runId, contentLevel: '1', seed: run.roundSeeds[0], start: '1', difficulty: 'easy' })
    await flushPromises()
    await wrapper.get('[data-cell-index="2"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 4,"]').trigger('click')
    await wrapper.get('[data-cell-index="3"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 6,"]').trigger('click')
    await flushPromises()
    expect(saveContentProgress).toHaveBeenCalledWith(TOURNAMENT_PROGRESS_ID, expect.objectContaining({
      results: [expect.objectContaining({ solved: true, score: 1500 }), null, null],
    }))
  })

  it('records zero points for an abandoned tournament round', async () => {
    const run = createTournamentProgress('77', 'easy')
    vi.mocked(loadContentProgress).mockResolvedValueOnce(run)
    const wrapper = await mountClassicView({ contentId: TOURNAMENT_PROGRESS_ID, contentItemId: run.runId, contentLevel: '1', seed: run.roundSeeds[0], start: '1', difficulty: 'easy' })
    await flushPromises()

    await wrapper.get('[aria-label="Menyerah dari permainan"]').trigger('click')
    const confirmation = wrapper.findAll('dialog').find((dialog) => dialog.text().includes('Menyerah dari permainan'))!
    confirmation.element.returnValue = 'confirm'
    await confirmation.trigger('close')
    await flushPromises()

    expect(saveContentProgress).toHaveBeenCalledWith(TOURNAMENT_PROGRESS_ID, expect.objectContaining({
      results: [expect.objectContaining({ solved: false, score: 0 }), null, null],
    }))
  })

  it('shows Classic difficulty picker before opening the board when entered via setup=1', async () => {
    vi.mocked(loadActiveGame).mockResolvedValue({
      schemaVersion: 3,
      mode: 'classic',
      puzzleId: '9999',
      seed: '101',
      generatorVersion: 4,
      fingerprint: '9999',
      contentId: null,
      contentItemId: null,
      contentLevel: null,
      difficulty: 'medium',
      difficultyRating: 80,
      highestTechnique: 'locked_candidate',
      dailyDate: null,
      timeLimitSeconds: null,
      remainingSeconds: null,
      timedOut: false,
      killerCages: [],
      puzzle: [...PUZZLE],
      solution: [...SOLUTION],
      entries: [...PUZZLE],
      notes: Array.from({ length: 81 }, () => []),
      elapsedSeconds: 45,
      hintsUsed: 0,
      mistakes: 0,
      completed: false,
      abandoned: false,
      undoStack: [],
      redoStack: [],
    })

    const wrapper = await mountClassicView({ setup: '1' })
    expect(wrapper.find('.sudoku-board').exists()).toBe(false)
    expect(wrapper.get('.resume-card').text()).toContain('Classic · Sedang')
    expect(wrapper.find('[aria-label="Tingkat kesulitan Classic"]').exists()).toBe(true)

    await wrapper.get('.resume-card .primary-button').trigger('click')
    await flushPromises()
    expect(wrapper.find('.sudoku-board').exists()).toBe(true)
  })

  it('shows difficulty picker, variant rules, and proper mode label for Sudoku X and Hyper Sudoku setup', async () => {
    vi.mocked(loadActiveGame).mockResolvedValue({
      schemaVersion: 3,
      mode: 'sudoku-x',
      puzzleId: '8888',
      seed: '202',
      generatorVersion: 1,
      fingerprint: '8888',
      contentId: null,
      contentItemId: null,
      contentLevel: null,
      difficulty: 'hard',
      difficultyRating: 180,
      highestTechnique: 'x_wing',
      dailyDate: null,
      timeLimitSeconds: null,
      remainingSeconds: null,
      timedOut: false,
      killerCages: [],
      puzzle: [...PUZZLE],
      solution: [...SOLUTION],
      entries: [...PUZZLE],
      notes: Array.from({ length: 81 }, () => []),
      elapsedSeconds: 30,
      hintsUsed: 0,
      mistakes: 0,
      completed: false,
      abandoned: false,
      undoStack: [],
      redoStack: [],
    })

    const wrapper = await mountClassicView({ mode: 'sudoku-x', setup: '1' })
    expect(wrapper.get('.resume-card').text()).toContain('Sudoku X · Sulit')
    expect(wrapper.find('[aria-label="Tingkat kesulitan Sudoku X"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('kedua diagonal utama')

    await wrapper.get('.panel-actions .primary-button').trigger('click')
    const confirmDialog = wrapper.findAll('dialog').find((d) => d.text().includes('Sudoku X'))!
    expect(confirmDialog.text()).not.toContain('sudoku-x')
    confirmDialog.element.returnValue = 'confirm'
    await confirmDialog.trigger('close')
    await flushPromises()

    expect(startVariantGame).toHaveBeenCalledWith('sudoku-x', 'hard', 1000, expect.any(String), undefined)
    expect(wrapper.find('.variant-diagonal-overlay').exists()).toBe(true)
    expect(wrapper.find('.variant-rule-note').exists()).toBe(true)
  })

  it('deletes the active variant mode when recovering from corrupt storage', async () => {
    vi.mocked(loadActiveGame).mockRejectedValueOnce(
      new AppIpcError('STORAGE_CORRUPT_DATA', 'Snapshot Hyper rusak.', {
        retryable: false,
      }),
    )

    const wrapper = await mountClassicView({ mode: 'hyper', setup: '1' })
    await wrapper.get('.banner-action').trigger('click')
    await flushPromises()
    expect(deleteActiveGame).toHaveBeenCalledWith('hyper')
  })

  it('passes variant parameter when requesting a hint in Hyper Sudoku', async () => {
    vi.mocked(startVariantGame).mockResolvedValueOnce({
      puzzle: [...PUZZLE],
      solution: [...SOLUTION],
      seed: '303',
      generatorVersion: 1,
      fingerprint: '7777',
      difficulty: 'easy',
      difficultyRating: 100,
      highestTechnique: 'naked_single',
      ratingSteps: 8,
      attempts: 1,
    })

    const wrapper = await mountClassicView({ mode: 'hyper', setup: '1' })
    await wrapper.get('.panel-actions .primary-button').trigger('click')
    await flushPromises()

    await wrapper.findAll('.tool-button').find((b) => b.text() === 'Petunjuk')!.trigger('click')
    const dialog = wrapper.findAll('dialog')[0]!.element as HTMLDialogElement
    dialog.returnValue = 'confirm'
    await wrapper.findAll('dialog')[0]!.trigger('close')
    await flushPromises()

    expect(requestClassicHint).toHaveBeenCalledWith(
      expect.any(Array),
      expect.any(Array),
      expect.any(Array),
      null,
      'hyper',
    )
    expect(wrapper.find('.variant-hyper-overlay').exists()).toBe(true)
  })
})
