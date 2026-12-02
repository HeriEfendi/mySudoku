import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { generateClassicUniquePuzzle } from '../api/classicGenerator'
import { generateKillerUniquePuzzle } from '../../killer/api/killerGenerator'
import { loadActiveGame, saveActiveGame } from '../api/gameStorage'
import GeneratorLabView from './GeneratorLabView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(false),
  invoke: vi.fn<typeof invoke>(),
}))
vi.mock('../api/classicGenerator', () => ({
  generateClassicUniquePuzzle: vi.fn<typeof generateClassicUniquePuzzle>(),
}))
vi.mock('../../killer/api/killerGenerator', () => ({
  generateKillerUniquePuzzle: vi.fn<typeof generateKillerUniquePuzzle>(),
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
    vi.mocked(generateClassicUniquePuzzle).mockResolvedValue({
      puzzle: Array.from({ length: 81 }, () => 0),
      solution,
      seed: '42',
      generatorVersion: 1,
      fingerprint: '123',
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
