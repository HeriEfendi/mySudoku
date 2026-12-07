import { createRouter, createWebHistory } from 'vue-router'
import HomeView from '../features/home/views/HomeView.vue'
import ClassicGameView from '../features/classic/views/ClassicGameView.vue'
import SettingsView from '../features/settings/views/SettingsView.vue'
import GeneratorLabView from '../features/classic/views/GeneratorLabView.vue'
import DailyChallengeView from '../features/daily/views/DailyChallengeView.vue'
import TimedChallengeView from '../features/timed/views/TimedChallengeView.vue'
import KillerGameView from '../features/killer/views/KillerGameView.vue'
import CardCollectionView from '../features/collections/views/CardCollectionView.vue'
import CityAdventureView from '../features/cityAdventure/views/CityAdventureView.vue'
import TournamentView from '../features/tournament/views/TournamentView.vue'
import StatsView from '../features/stats/views/StatsView.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'home',
      component: HomeView,
    },
    {
      path: '/classic',
      name: 'classic',
      component: ClassicGameView,
    },
    {
      path: '/settings',
      name: 'settings',
      component: SettingsView,
    },
    { path: '/daily', name: 'daily', component: DailyChallengeView },
    { path: '/timed', name: 'timed', component: TimedChallengeView },
    { path: '/killer', name: 'killer', component: KillerGameView },
    { path: '/collections', name: 'collections', component: CardCollectionView },
    { path: '/cities', name: 'cities', component: CityAdventureView },
    { path: '/tournament', name: 'tournament', component: TournamentView },
    { path: '/stats', name: 'stats', component: StatsView },
    {
      path: '/lab',
      name: 'generator-lab',
      component: GeneratorLabView,
    },
  ],
})

export default router
