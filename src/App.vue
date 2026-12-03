<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from './app/AppShell.vue'
import { initializeTheme } from './shared/theme/themePreference'

const route = useRoute()

const pageSubtitle = computed(() => {
  if (route.name === 'classic') return 'Permainan Classic'
  if (route.name === 'daily') return 'Daily Challenge'
  if (route.name === 'timed') return 'Tantangan Waktu'
  if (route.name === 'killer') return 'Killer Sudoku'
  if (route.name === 'collections') return 'Koleksi Kartu'
  if (route.name === 'cities') return 'Petualangan Kota'
  if (route.name === 'settings') return 'Pengaturan'
  if (route.name === 'generator-lab') return 'Laboratorium Generator'
  return 'Sudoku Offline'
})

onMounted(() => {
  void initializeTheme()
})
</script>

<template>
  <AppShell :subtitle="pageSubtitle">
    <RouterView />
  </AppShell>
</template>
