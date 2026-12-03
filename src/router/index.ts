import { createRouter, createWebHistory } from 'vue-router'
import HomeView from '../features/home/views/HomeView.vue'
import ClassicGameView from '../features/classic/views/ClassicGameView.vue'
import SettingsView from '../features/settings/views/SettingsView.vue'
import GeneratorLabView from '../features/classic/views/GeneratorLabView.vue'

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
    {
      path: '/lab',
      name: 'generator-lab',
      component: GeneratorLabView,
    },
  ],
})

export default router
