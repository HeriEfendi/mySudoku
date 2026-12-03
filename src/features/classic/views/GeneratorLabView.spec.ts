import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke, isTauri } from '@tauri-apps/api/core'
import {
  cancelGeneration,
  createRandomSeed,
  generateClassicRatedPuzzle,
} from '../api/classicGenerator'
import { generateKillerRatedPuzzle } from '../../killer/api/killerGenerator'
import { loadActiveGame, saveActiveGame } from '../api/gameStorage'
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
vi.mock('../api/gameStorage', () => ({
  loadActiveGame: vi.fn<typeof loadActiveGame>(),
  saveActiveGame: vi.fn<typeof saveActiveGame>(),
}))

const solution = Array.from(
  '534678912672195348198342567859761423426853791713924856961537284287419635345286179',
  Number,
)

describe('GeneratorLabView', () => {
  beforeEach(() => {
    vi.mocked(cancelGeneration).mockResolvedValue(true)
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
})
