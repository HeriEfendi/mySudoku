import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { isTauri } from '@tauri-apps/api/core'
import { AppIpcError } from '../../../shared/api/ipcError'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import { deleteActiveGame, loadActiveGame, loadClassicStats } from '../../classic/api/gameStorage'
import HomeView from './HomeView.vue'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(true),
}))
vi.mock('../../classic/api/gameStorage', () => ({
  deleteActiveGame: vi.fn<typeof deleteActiveGame>(),
  loadActiveGame: vi.fn<typeof loadActiveGame>(),
  loadClassicStats: vi.fn<typeof loadClassicStats>(),
}))

const activeSnapshot: ActiveGameSnapshot = {
  schemaVersion: 2,
  mode: 'classic',
  puzzleId: '123',
  seed: '42',
  generatorVersion: 4,
  fingerprint: '123',
  difficulty: 'medium',
  difficultyRating: 80,
  highestTechnique: 'locked_candidate',
  dailyDate: null,
  timeLimitSeconds: null,
  remainingSeconds: null,
  timedOut: false,
  killerCages: [],
  contentId: null,
  contentItemId: null,
  contentLevel: null,
  puzzle: Array.from({ length: 81 }, () => 0),
  solution: Array.from({ length: 81 }, () => 1),
  entries: Array.from({ length: 81 }, (_, idx) => (idx < 30 ? 1 : 0)),
  notes: Array.from({ length: 81 }, () => []),
  elapsedSeconds: 75,
  hintsUsed: 1,
  completed: false,
  abandoned: false,
  undoStack: [],
  redoStack: [],
}

async function mountHome() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: HomeView },
      { path: '/classic', component: { template: '<div />' } },
      { path: '/settings', component: { template: '<div />' } },
    ],
  })
  await router.push('/')
  await router.isReady()

  const wrapper = mount(HomeView, { global: { plugins: [router] } })
  await flushPromises()
  return { wrapper, router }
}

describe('HomeView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(loadActiveGame).mockResolvedValue(null)
    vi.mocked(loadClassicStats).mockResolvedValue([])
    vi.mocked(deleteActiveGame).mockResolvedValue()
  })

  it('shows active Classic game resume card and stats summary', async () => {
    vi.mocked(loadActiveGame).mockResolvedValueOnce(activeSnapshot)
    vi.mocked(loadClassicStats).mockResolvedValueOnce([
      {
        mode: 'classic',
        difficulty: 'medium',
        completedCount: 3,
        timedOutCount: 0,
        bestTimeSeconds: 95,
        totalTimeSeconds: 320,
        totalHintsUsed: 2,
      },
    ])

    const { wrapper } = await mountHome()
    expect(wrapper.find('.resume-box').exists()).toBe(true)
    expect(wrapper.get('.resume-box').text()).toContain('Sedang')
    expect(wrapper.get('.resume-box').text()).toContain('01:15')
    expect(wrapper.get('.stats-list').text()).toContain('01:35')
    expect(wrapper.find('[aria-label="Pilih tingkat kesulitan Classic"]').exists()).toBe(false)
  })

  it('opens Classic difficulty selection route from the compact start button', async () => {
    const { wrapper, router } = await mountHome()
    await wrapper.get('.hero-actions .primary-button').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/classic')
    expect(router.currentRoute.value.query.setup).toBe('1')
  })

  it('shows recovery action when stored Classic snapshot is corrupt', async () => {
    vi.mocked(loadActiveGame).mockRejectedValueOnce(
      new AppIpcError('STORAGE_UNSUPPORTED_SCHEMA', 'Versi skema tidak didukung.', {
        retryable: false,
      }),
    )

    const { wrapper } = await mountHome()
    expect(wrapper.get('[role="alert"]').text()).toContain('Versi skema tidak didukung.')
    await wrapper.get('.banner-action').trigger('click')
    await flushPromises()
    expect(deleteActiveGame).toHaveBeenCalledWith('classic')
  })
})
