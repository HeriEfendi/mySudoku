import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { isTauri } from '@tauri-apps/api/core'
import TournamentView from './TournamentView.vue'
import { loadContentProgress, saveContentProgress } from '../../../shared/api/contentProgress'
import { loadActiveGame } from '../../classic/api/gameStorage'
import { createTournamentProgress, recordTournamentRound, type TournamentProgress } from '../api/tournament'

vi.mock('@tauri-apps/api/core', () => ({ isTauri: vi.fn<typeof isTauri>() }))
vi.mock('../../../shared/api/contentProgress', () => ({ loadContentProgress: vi.fn<typeof loadContentProgress>(), saveContentProgress: vi.fn<typeof saveContentProgress>() }))
vi.mock('../../classic/api/gameStorage', () => ({ loadActiveGame: vi.fn<typeof loadActiveGame>() }))
vi.mock('../../classic/api/classicGenerator', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../classic/api/classicGenerator')>()
  return { ...actual, warmSeededClassicPuzzles: vi.fn<typeof actual.warmSeededClassicPuzzles>().mockResolvedValue(undefined) }
})

async function mountView() {
  const router = createRouter({ history: createMemoryHistory(), routes: [
    { path: '/tournament', component: TournamentView },
    { path: '/classic', component: { template: '<div>game</div>' } },
  ] })
  await router.push('/tournament')
  await router.isReady()
  const wrapper = mount(TournamentView, { global: { plugins: [router] } })
  await flushPromises()
  return { router, wrapper }
}

describe('TournamentView', () => {
  beforeEach(() => {
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(loadContentProgress).mockResolvedValue(null)
    vi.mocked(saveContentProgress).mockResolvedValue()
    vi.mocked(loadActiveGame).mockResolvedValue(null)
  })

  it('saves a seeded three-round timed tournament and starts the selected difficulty and time limit', async () => {
    const { router, wrapper } = await mountView()
    await wrapper.get('[aria-label="Batas waktu per ronde"] [role="radio"][aria-checked="false"]').trigger('click')
    await wrapper.get('[aria-label="Tingkat Turnamen"] [role="radio"][aria-checked="false"]').trigger('click')
    await wrapper.get('.primary-button').trigger('click')
    await flushPromises()
    expect(saveContentProgress).toHaveBeenCalledWith('local-tournament-v1', expect.objectContaining({
      difficulty: 'medium',
      roundTimeSeconds: 300,
      roundSeeds: [expect.any(String), expect.any(String), expect.any(String)],
      results: [null, null, null],
    }))
    expect(router.currentRoute.value.path).toBe('/classic')
    expect(router.currentRoute.value.query.mode).toBe('timed')
    expect(router.currentRoute.value.query.timeLimit).toBe('300')
    expect(router.currentRoute.value.query.contentLevel).toBe('1')
    expect(router.currentRoute.value.query.difficulty).toBe('medium')
  })

  it('shows the documented final medal and score after all three rounds', async () => {
    let finished: TournamentProgress = createTournamentProgress('90', 'easy')
    finished = recordTournamentRound(finished, 1, true, 0, 0)
    finished = recordTournamentRound(finished, 2, true, 0, 0)
    finished = recordTournamentRound(finished, 3, true, 0, 0)
    vi.mocked(loadContentProgress).mockResolvedValueOnce(finished)
    const { wrapper } = await mountView()
    expect(wrapper.find('.medal-result').text()).toContain('Medali Emas')
    expect(wrapper.find('.medal-result').text()).toContain('4500 / 4500')
  })

  it('continues the next seeded round from the saved tournament manifest', async () => {
    let progress = createTournamentProgress('155', 'hard')
    progress = recordTournamentRound(progress, 1, true, 75, 1)
    vi.mocked(loadContentProgress).mockResolvedValueOnce(progress)
    const { router, wrapper } = await mountView()
    await wrapper.get('.primary-button').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.query.contentLevel).toBe('2')
    expect(router.currentRoute.value.query.seed).toBe(progress.roundSeeds[1])
    expect(router.currentRoute.value.query.difficulty).toBe('hard')
  })
})
