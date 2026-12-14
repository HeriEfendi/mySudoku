import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { isTauri } from '@tauri-apps/api/core'
import CardCollectionView from './CardCollectionView.vue'
import { CARD_COLLECTION_ID, CARD_COLLECTION_LEVELS } from '../api/cardCollection'
import { loadContentProgress } from '../api/contentProgress'

vi.mock('@tauri-apps/api/core', () => ({ isTauri: vi.fn<typeof isTauri>() }))
vi.mock('../api/contentProgress', () => ({ loadContentProgress: vi.fn<typeof loadContentProgress>() }))
vi.mock('../../classic/api/classicGenerator', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../classic/api/classicGenerator')>()
  return { ...actual, warmSeededClassicPuzzles: vi.fn<typeof actual.warmSeededClassicPuzzles>().mockResolvedValue(undefined) }
})

async function mountView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/collections', component: CardCollectionView },
      { path: '/classic', component: { template: '<div>game</div>' } },
    ],
  })
  await router.push('/collections')
  await router.isReady()
  const wrapper = mount(CardCollectionView, { global: { plugins: [router] } })
  await flushPromises()
  return { router, wrapper }
}

describe('CardCollectionView', () => {
  beforeEach(() => {
    vi.mocked(isTauri).mockReturnValue(false)
    vi.mocked(loadContentProgress).mockResolvedValue({ completedLevels: [] })
  })

  it('shows the ten original challenges and starts the selected seeded level', async () => {
    const { router, wrapper } = await mountView()
    expect(wrapper.findAll('.level-card')).toHaveLength(10)
    await wrapper.findAll('.level-card')[2]!.get('button').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/classic')
    expect(router.currentRoute.value.query.collection).toBe(CARD_COLLECTION_ID)
    expect(router.currentRoute.value.query.collectionLevel).toBe('3')
    expect(router.currentRoute.value.query.seed).toMatch(/^\d+$/)
    expect(CARD_COLLECTION_LEVELS[2]?.difficulty).toBe('medium')
  })

  it('reveals the original reward after all ten local levels are complete', async () => {
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(loadContentProgress).mockResolvedValue({ completedLevels: CARD_COLLECTION_LEVELS.map((level) => level.id) })
    const { wrapper } = await mountView()
    expect(wrapper.find('.reward-card').exists()).toBe(true)
    expect(wrapper.text()).toContain('Penjaga Pola')
  })
})
