<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from './app/AppShell.vue'
import { initializeTheme } from './shared/theme/themePreference'
import { isTauri } from '@tauri-apps/api/core'
import { warmPuzzleCaches } from './features/classic/api/classicGenerator'
import { localIsoDate } from './features/daily/api/dailyChallenge'
import { initializeCityCampaign } from './features/cityAdventure/api/cityCampaignStorage'

const route = useRoute()
const isGameplayRoute = computed(() => ['classic', 'killer'].includes(String(route.name ?? '')))

const pageSubtitle = computed(() => {
  if (route.name === 'classic') return 'Permainan Classic'
  if (route.name === 'daily') return 'Daily Challenge'
  if (route.name === 'timed') return 'Tantangan Waktu'
  if (route.name === 'killer') return 'Killer Sudoku'
  if (route.name === 'collections') return 'Koleksi Kartu'
  if (route.name === 'cities') return 'Petualangan Kota'
  if (route.name === 'tournament') return 'Turnamen Lokal'
  if (route.name === 'settings') return 'Pengaturan'
  if (route.name === 'generator-lab') return 'Laboratorium Generator'
  return 'Sudoku Offline'
})

onMounted(() => {
  void initializeTheme()
  if (isTauri()) {
    void initializeCityCampaign().catch(() => undefined)
    void warmPuzzleCaches(localIsoDate()).catch(() => undefined)
  }
})
</script>

<template>
  <AppShell :subtitle="pageSubtitle" :focus-mode="isGameplayRoute">
    <RouterView />
  </AppShell>
</template>
