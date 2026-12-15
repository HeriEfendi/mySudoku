import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { isTauri } from '@tauri-apps/api/core'
import { useRouter } from 'vue-router'
import { loadDailySummary, openDailyChallenge } from '../api/dailyChallenge'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import type { DailyArchiveEntryDto } from '../api/DailyArchiveEntryDto'
import DailyChallengeView from './DailyChallengeView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(true),
}))

vi.mock('vue-router', () => ({
  useRouter: vi.fn<typeof useRouter>(),
}))

vi.mock('../api/dailyChallenge', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../api/dailyChallenge')>()
  return {
    ...actual,
    loadDailySummary: vi.fn<typeof loadDailySummary>(),
    openDailyChallenge: vi.fn<typeof openDailyChallenge>(),
  }
})

function buildNovemberEntries(): DailyArchiveEntryDto[] {
  return Array.from({ length: 30 }, (_, index) => {
    const day = String(index + 1).padStart(2, '0')
    return {
      dateIso: `2026-11-${day}`,
      difficulty: 'medium',
      generatorVersion: 1,
      completed: true,
      inProgress: false,
      elapsedSeconds: 120,
      hintsUsed: 0,
    }
  })
}

describe('DailyChallengeView', () => {
  const push = vi.fn<() => Promise<void>>()

  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date(2026, 11, 15, 10, 0, 0))
    vi.clearAllMocks()
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(useRouter).mockReturnValue({ push } as unknown as ReturnType<typeof useRouter>)
    vi.mocked(loadDailySummary).mockResolvedValue({
      firstReleaseDate: '2026-12-01',
      currentStreak: 2,
      bestStreak: 5,
      totalCompleted: 32,
      entries: [
        {
          dateIso: '2026-12-14',
          difficulty: 'easy',
          generatorVersion: 1,
          completed: true,
          inProgress: false,
          elapsedSeconds: 95,
          hintsUsed: 0,
        },
        {
          dateIso: '2026-12-15',
          difficulty: 'medium',
          generatorVersion: 1,
          completed: false,
          inProgress: true,
          elapsedSeconds: 42,
          hintsUsed: 0,
        },
        ...buildNovemberEntries(),
      ],
    })
    vi.mocked(openDailyChallenge).mockResolvedValue({} as ActiveGameSnapshot)
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('menampilkan kalender bulan berjalan, total bintang, dan menonaktifkan tanggal masa depan', async () => {
    const wrapper = mount(DailyChallengeView)
    await flushPromises()

    expect(wrapper.get('.calendar-header__title h3').text()).toBe('Desember 2026')
    expect(wrapper.get('.star-counter').text()).toContain('1/31')
    expect(wrapper.find('.trophy-status').exists()).toBe(false)

    const nextButton = wrapper.get('button[aria-label="Bulan berikutnya"]')
    expect((nextButton.element as HTMLButtonElement).disabled).toBe(true)

    const futureDay = wrapper.get('button[aria-label^="2026-12-16"]')
    expect((futureDay.element as HTMLButtonElement).disabled).toBe(true)

    const todayButton = wrapper.get('.play-button')
    expect(todayButton.text()).toBe('Lanjutkan')
  })

  it('memungkinkan mundur ke bulan sebelumnya, menampilkan piala penuh, dan memainkan tanggal lampau', async () => {
    const wrapper = mount(DailyChallengeView)
    await flushPromises()

    await wrapper.get('button[aria-label="Bulan sebelumnya"]').trigger('click')

    expect(wrapper.get('.calendar-header__title h3').text()).toBe('November 2026')
    expect(wrapper.get('.star-counter').text()).toContain('30/30')
    expect(wrapper.get('.trophy-status').text()).toBe('Piala November 2026 Diraih!')

    const nextButton = wrapper.get('button[aria-label="Bulan berikutnya"]')
    expect((nextButton.element as HTMLButtonElement).disabled).toBe(false)

    await wrapper.get('button[aria-label^="2026-11-10"]').trigger('click')
    await wrapper.get('.play-button').trigger('click')
    await flushPromises()

    expect(openDailyChallenge).toHaveBeenCalledWith('2026-11-10', '2026-12-15')
    expect(push).toHaveBeenCalledWith({ path: '/classic', query: { mode: 'daily' } })
  })
})
