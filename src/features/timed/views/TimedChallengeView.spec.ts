import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { isTauri } from '@tauri-apps/api/core'
import { useRouter } from 'vue-router'
import { startClassicGame } from '../../classic/api/classicGenerator'
import { saveActiveGame } from '../../classic/api/gameStorage'
import TimedChallengeView from './TimedChallengeView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(true),
}))

vi.mock('vue-router', () => ({
  useRouter: vi.fn<typeof useRouter>(),
}))

vi.mock('../../classic/api/classicGenerator', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../classic/api/classicGenerator')>()
  return {
    ...actual,
    startClassicGame: vi.fn<typeof startClassicGame>(),
  }
})

vi.mock('../../classic/api/gameStorage', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../classic/api/gameStorage')>()
  return {
    ...actual,
    saveActiveGame: vi.fn<typeof saveActiveGame>(),
  }
})

describe('TimedChallengeView', () => {
  const push = vi.fn<() => Promise<void>>()

  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(useRouter).mockReturnValue({ push } as unknown as ReturnType<typeof useRouter>)
    vi.mocked(startClassicGame).mockResolvedValue({
      seed: '12345',
      generatorVersion: 1,
      fingerprint: 'fp-timed',
      difficulty: 'medium',
      difficultyRating: 2,
      highestTechnique: 'hidden_single',
      ratingSteps: 0,
      attempts: 1,
      puzzle: Array(81).fill(0),
      solution: Array(81).fill(1),
    })
    vi.mocked(saveActiveGame).mockResolvedValue()
  })

  it('menampilkan ringkasan stopwatch dan memperbarui pilihan kesulitan serta durasi', async () => {
    const wrapper = mount(TimedChallengeView)

    expect(wrapper.get('.timer-svg text').text()).toBe('05:00')
    expect(wrapper.get('.timed-summary-grid').text()).toContain('Mudah')
    expect(wrapper.get('.timed-summary-grid').text()).toContain('5 menit')

    const mediumButton = wrapper.findAll('.difficulty-option').find((btn) => btn.text().includes('Sedang'))
    await mediumButton!.trigger('click')

    const tenMinButton = wrapper.findAll('.duration-option').find((btn) => btn.text().includes('10 Menit'))
    await tenMinButton!.trigger('click')

    expect(wrapper.get('.timer-svg text').text()).toBe('10:00')
    expect(wrapper.get('.timed-summary-grid').text()).toContain('Sedang')
    expect(wrapper.get('.timed-summary-grid').text()).toContain('10 menit')

    await wrapper.get('.start-button').trigger('click')
    await flushPromises()

    expect(startClassicGame).toHaveBeenCalledWith('medium', expect.any(Number), expect.any(String))
    expect(saveActiveGame).toHaveBeenCalledWith(
      expect.objectContaining({
        mode: 'timed',
        timeLimitSeconds: 600,
        remainingSeconds: 600,
      }),
    )
    expect(push).toHaveBeenCalledWith({ path: '/classic', query: { mode: 'timed' } })
  })
})
