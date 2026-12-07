import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { AppIpcError } from '../../../shared/api/ipcError'
import {
  cancelGeneration,
  createRandomSeed,
  generateClassicRatedPuzzle,
} from '../api/classicGenerator'
import { generateKillerRatedPuzzle } from '../../killer/api/killerGenerator'
import { deleteActiveGame, loadActiveGame, saveActiveGame } from '../api/gameStorage'
import GeneratorLabView from './GeneratorLabView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(false),
  invoke: vi.fn<typeof invoke>(),
}))
vi.mock('../api/classicGenerator', () => ({
  cancelGeneration: vi.fn<typeof cancelGeneration>(),
  createRandomSeed: vi.fn<typeof createRandomSeed>(),
  generateClassicRatedPuzzle: vi.fn<typeof generateClassicRatedPuzzle>(),
}))
vi.mock('../../killer/api/killerGenerator', () => ({
  generateKillerRatedPuzzle: vi.fn<typeof generateKillerRatedPuzzle>(),
}))
vi.mock('../api/gameStorage', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../api/gameStorage')>()
  return {
    ...actual,
    deleteActiveGame: vi.fn<typeof deleteActiveGame>(),
    loadActiveGame: vi.fn<typeof loadActiveGame>(),
    saveActiveGame: vi.fn<typeof saveActiveGame>(),
  }
})

const solution = Array.from(
  '534678912672195348198342567859761423426853791713924856961537284287419635345286179',
  Number,
)

describe('GeneratorLabView', () => {
  beforeEach(() => {
    vi.mocked(isTauri).mockReturnValue(false)
    vi.mocked(cancelGeneration).mockResolvedValue(true)
    vi.mocked(deleteActiveGame).mockResolvedValue()
    vi.mocked(loadActiveGame).mockResolvedValue(null)
    vi.mocked(generateClassicRatedPuzzle).mockResolvedValue({
      puzzle: Array.from({ length: 81 }, () => 0),
      solution,
      seed: '42',
      generatorVersion: 1,
      fingerprint: '123',
      difficulty: 'easy',
      difficultyRating: 410,
      highestTechnique: 'naked_single',
      ratingSteps: 41,
      attempts: 1,
    })
    vi.mocked(generateKillerRatedPuzzle).mockResolvedValue({
      puzzle: Array.from({ length: 81 }, () => 0),
      solution,
      cages: [],
      seed: '42',
      generatorVersion: 2,
      fingerprint: '456',
      difficulty: 'easy',
      difficultyRating: 300,
      highestTechnique: 'cage_combination',
      ratingSteps: 30,
      attempts: 1,
    })
  })

  it('requests the selected Classic rating and limit instead of treating clue count as difficulty', async () => {
    const wrapper = mount(GeneratorLabView)

    await wrapper.get('.primary-button').trigger('click')

    expect(generateClassicRatedPuzzle).toHaveBeenCalledWith(
      '20261202',
      'easy',
      1000,
      expect.any(String),
    )
  })

  it('requests the selected Killer rating with cancellation support', async () => {
    const wrapper = mount(GeneratorLabView)

    await wrapper.get('.mode-switch button:nth-child(2)').trigger('click')
    await wrapper.get('#killer-difficulty').setValue('hard')
    await wrapper.get('.primary-button').trigger('click')

    expect(generateKillerRatedPuzzle).toHaveBeenCalledWith(
      '20261202',
      'hard',
      200,
      expect.any(String),
    )
  })

  it('sends a cancellation request for the active generation ID', async () => {
    let resolveGeneration!: (
      result: Awaited<ReturnType<typeof generateClassicRatedPuzzle>>,
    ) => void
    vi.mocked(generateClassicRatedPuzzle).mockImplementation(
      () =>
        new Promise((resolve) => {
          resolveGeneration = resolve
        }),
    )
    const wrapper = mount(GeneratorLabView)

    await wrapper.get('.primary-button').trigger('click')
    await wrapper.get('.cancel-button').trigger('click')

    expect(cancelGeneration).toHaveBeenCalledWith(expect.any(String))
    resolveGeneration({
      puzzle: Array.from({ length: 81 }, () => 0),
      solution,
      seed: '42',
      generatorVersion: 1,
      fingerprint: '123',
      difficulty: 'easy',
      difficultyRating: 410,
      highestTechnique: 'naked_single',
      ratingSteps: 41,
      attempts: 1,
    })
  })

  it('preserves Classic entries when switching generator modes', async () => {
    const wrapper = mount(GeneratorLabView)

    await wrapper.get('.primary-button').trigger('click')
    await wrapper.get('[data-cell-index="0"]').trigger('click')
    await wrapper.get('[aria-label^="Angka 5,"]').trigger('click')
    await wrapper.get('.mode-switch button:nth-child(2)').trigger('click')
    await wrapper.get('.mode-switch button:nth-child(1)').trigger('click')

    expect(wrapper.get('[data-cell-index="0"]').text()).toBe('5')
  })

  it('handles typed CANCELLED errors as status and displays ATTEMPTS_EXHAUSTED clearly', async () => {
    vi.mocked(generateClassicRatedPuzzle).mockRejectedValueOnce(
      new AppIpcError('CANCELLED', 'Generasi puzzle dibatalkan.', { retryable: true }),
    )
    const wrapper = mount(GeneratorLabView)

    await wrapper.get('.primary-button').trigger('click')
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
    expect(wrapper.get('[role="status"]').text()).toBe('Pembuatan puzzle dibatalkan.')

    vi.mocked(generateClassicRatedPuzzle).mockRejectedValueOnce(
      new AppIpcError(
        'ATTEMPTS_EXHAUSTED',
        'Tingkat Classic Master belum tercapai setelah 1000 percobaan.',
        { retryable: true },
      ),
    )
    await wrapper.get('.primary-button').trigger('click')
    expect(wrapper.get('[role="alert"]').text()).toContain('Classic Master belum tercapai')
  })

  it('offers storage reset recovery when local snapshot is corrupt or unsupported', async () => {
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(loadActiveGame).mockRejectedValueOnce(
      new AppIpcError('STORAGE_CORRUPT_DATA', 'Data permainan tersimpan rusak.', {
        retryable: false,
      }),
    )

    const wrapper = mount(GeneratorLabView)
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toBe('Data permainan tersimpan rusak.')
    const resetButton = wrapper.findAll('button').find((btn) => btn.text().includes('Hapus data rusak'))
    expect(resetButton).toBeDefined()
    await resetButton!.trigger('click')
    expect(deleteActiveGame).toHaveBeenCalledWith('classic')
  })
})
