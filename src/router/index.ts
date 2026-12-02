import { createRouter, createWebHistory } from 'vue-router'
import GeneratorLabView from '../features/classic/views/GeneratorLabView.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'generator-lab',
      component: GeneratorLabView,
    },
  ],
})

export default router
