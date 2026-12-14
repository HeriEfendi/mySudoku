import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { isTauri } from '@tauri-apps/api/core'
import CityAdventureView from './CityAdventureView.vue'
import { CITY_STORIES, validateCityStories } from '../api/cityStories'
import { completeCityLevel, createEmptyCityCampaign } from '../api/cityCampaign'
import { loadContentProgress, saveContentProgress } from '../../collections/api/contentProgress'

vi.mock('@tauri-apps/api/core', () => ({ isTauri: vi.fn<typeof isTauri>() }))
vi.mock('../../collections/api/contentProgress', () => ({
  loadContentProgress: vi.fn<typeof loadContentProgress>(),
  saveContentProgress: vi.fn<typeof saveContentProgress>(),
}))
vi.mock('../../classic/api/classicGenerator', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../classic/api/classicGenerator')>()
  return { ...actual, warmSeededClassicPuzzles: vi.fn<typeof actual.warmSeededClassicPuzzles>().mockResolvedValue(undefined) }
})

async function mountView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/cities', component: CityAdventureView },
      { path: '/classic', component: { template: '<div>game</div>' } },
    ],
  })
  await router.push('/cities')
  await router.isReady()
  const wrapper = mount(CityAdventureView, { global: { plugins: [router] } })
  await flushPromises()
  return { router, wrapper }
}

describe('CityAdventureView', () => {
  beforeEach(() => {
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(saveContentProgress).mockResolvedValue()
  })

  it('creates and saves a stable offline city order with 50 levels per city', async () => {
    vi.mocked(loadContentProgress).mockResolvedValueOnce(null)
    const { router, wrapper } = await mountView()
    expect(CITY_STORIES).toHaveLength(50)
    expect(validateCityStories(CITY_STORIES)).toBe(true)
    expect(wrapper.findAll('.city-choice')).toHaveLength(50)
    expect(saveContentProgress).toHaveBeenCalledTimes(1)
    expect(wrapper.findAll('.level-button')).toHaveLength(50)
    expect(wrapper.findAll('.piece-cover .is-open')).toHaveLength(0)
    expect(wrapper.findAll('.level-button')[1]!.attributes('disabled')).toBeDefined()
    expect(wrapper.findAll('.city-choice')[1]!.attributes('disabled')).toBeDefined()
    await wrapper.findAll('.level-button')[0]!.trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/classic')
    expect(router.currentRoute.value.query.contentId).toBe('city-campaign-v1')
    expect(router.currentRoute.value.query.contentItemId).toBeTruthy()
    expect(router.currentRoute.value.query.contentLevel).toBe('1')
  })

  it('unlocks the next city and achievement only after the current city has 50 completions', async () => {
    let campaign = createEmptyCityCampaign(CITY_STORIES, 12)
    const firstCity = campaign.assignment.cityOrder[0]!
    for (let level = 1; level <= 50; level++) campaign = completeCityLevel(campaign, firstCity, level)
    vi.mocked(loadContentProgress).mockResolvedValueOnce(campaign)
    const { wrapper } = await mountView()
    const first = wrapper.findAll('.city-choice')[0]!
    const second = wrapper.findAll('.city-choice')[1]!
    expect(first.attributes('disabled')).toBeUndefined()
    expect(first.text()).toContain('★')
    expect(second.attributes('disabled')).toBeUndefined()
    expect(wrapper.findAll('.piece-cover .is-open')).toHaveLength(50)
  })

  it('reveals only one additional picture tile for a single completed level', async () => {
    const campaign = createEmptyCityCampaign(CITY_STORIES, 90)
    const firstCity = campaign.assignment.cityOrder[0]!
    campaign.completedLevelsByCity[firstCity] = [1]
    vi.mocked(loadContentProgress).mockResolvedValueOnce(campaign)
    const { wrapper } = await mountView()
    expect(wrapper.findAll('.piece-cover .is-open')).toHaveLength(1)
    expect(wrapper.findAll('.level-button')[1]!.attributes('disabled')).toBeUndefined()
    expect(wrapper.findAll('.level-button')[2]!.attributes('disabled')).toBeDefined()
  })
})
