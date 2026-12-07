import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { isTauri } from '@tauri-apps/api/core'
import { loadClassicStats } from '../../classic/api/gameStorage'
import { loadDailySummary } from '../../daily/api/dailyChallenge'
import { loadContentProgress } from '../../collections/api/contentProgress'
import StatsView from './StatsView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(true),
}))
vi.mock('../../classic/api/gameStorage', () => ({
  loadClassicStats: vi.fn<typeof loadClassicStats>(),
}))
vi.mock('../../daily/api/dailyChallenge', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../daily/api/dailyChallenge')>()
  return {
    ...actual,
    loadDailySummary: vi.fn<typeof loadDailySummary>(),
  }
})
vi.mock('../../collections/api/contentProgress', () => ({
  loadContentProgress: vi.fn<typeof loadContentProgress>(),
}))

describe('StatsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(loadClassicStats).mockResolvedValue([
      {
        mode: 'classic',
        difficulty: 'easy',
        completedCount: 2,
        timedOutCount: 0,
        bestTimeSeconds: 80,
        totalTimeSeconds: 200,
        totalHintsUsed: 1,
      },
      {
        mode: 'timed',
        difficulty: 'medium',
        completedCount: 1,
        timedOutCount: 1,
        bestTimeSeconds: 180,
        totalTimeSeconds: 480,
        totalHintsUsed: 2,
      },
    ])
    vi.mocked(loadDailySummary).mockResolvedValue({
      firstReleaseDate: '2026-12-01',
      currentStreak: 3,
      bestStreak: 5,
      totalCompleted: 7,
      entries: [],
    })
    vi.mocked(loadContentProgress).mockResolvedValue({ completedLevels: [1, 2] })
  })

  it('renders cross-mode stats, daily streak, and local content progress', async () => {
    const wrapper = mount(StatsView)
    await flushPromises()

    expect(wrapper.text()).toContain('Classic')
    expect(wrapper.text()).toContain('Tantangan Waktu')
    expect(wrapper.text()).toContain('11:20')
    expect(wrapper.text()).toContain('Rangkaian saat ini: 3 hari')
    expect(wrapper.text()).toContain('2 / 10')
  })
})
