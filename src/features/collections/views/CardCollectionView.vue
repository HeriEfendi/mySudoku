<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { CARD_COLLECTION_ID, CARD_COLLECTION_PACKAGE_VERSION, CARD_COLLECTION_LEVELS, EMPTY_CARD_COLLECTION_PROGRESS, type CardCollectionProgress, validateCardCollectionPackage } from '../api/cardCollection'
import { warmSeededClassicPuzzles } from '../../classic/api/classicGenerator'
import { loadContentProgress, saveContentProgress } from '../api/contentProgress'

const router = useRouter()
const progress = ref<CardCollectionProgress>(EMPTY_CARD_COLLECTION_PROGRESS)
const error = ref('')
const completeCount = computed(() => progress.value.completedLevels.length)
const unlocked = computed(() => CARD_COLLECTION_LEVELS.every((level) => progress.value.completedLevels.includes(level.id)))

onMounted(async () => {
  if (!validateCardCollectionPackage(CARD_COLLECTION_LEVELS, CARD_COLLECTION_PACKAGE_VERSION)) {
    error.value = 'Paket Koleksi Kartu rusak atau versinya tidak didukung.'
    return
  }
  if (!isTauri()) return
  try {
    const stored = await loadContentProgress<CardCollectionProgress>(CARD_COLLECTION_ID, EMPTY_CARD_COLLECTION_PROGRESS)
    progress.value = { completedLevels: stored.completedLevels.filter((id) => CARD_COLLECTION_LEVELS.some((level) => level.id === id)) }
    const nextTargets = CARD_COLLECTION_LEVELS
      .filter((level) => !progress.value.completedLevels.includes(level.id))
      .slice(0, 2)
      .map((level) => ({ difficulty: level.difficulty, seed: String(level.seed) }))
    void warmSeededClassicPuzzles(nextTargets).catch(() => undefined)
  } catch (cause) { error.value = toAppIpcError(cause, 'Progres koleksi gagal dimuat.').message }
})

async function resetProgress() {
  try {
    await saveContentProgress(CARD_COLLECTION_ID, EMPTY_CARD_COLLECTION_PROGRESS)
    progress.value = EMPTY_CARD_COLLECTION_PROGRESS
    error.value = ''
  } catch (cause) { error.value = toAppIpcError(cause, 'Progres koleksi gagal direset.').message }
}

function play(levelId: number, difficulty: string) {
  const seed = CARD_COLLECTION_LEVELS.find((level) => level.id === levelId)?.seed
  if (!seed) return
  void router.push({ path: '/classic', query: { difficulty, seed: String(seed), start: '1', collection: CARD_COLLECTION_ID, collectionLevel: String(levelId) } })
}
</script>

<template>
  <main class="collection-page">
    <StatusBanner v-if="error" kind="error" :message="error" action-label="Reset progres lokal" @action="resetProgress" />
    <section class="collection-hero">
      <div class="collection-art" aria-hidden="true">
        <svg viewBox="0 0 160 120"><path d="M20 93 50 39l17 30 18-42 55 66Z"/><circle cx="124" cy="27" r="13"/><path d="M28 97h112M39 86h91"/></svg>
      </div>
      <div><p class="eyebrow">KOLEKSI KARTU · OFFLINE</p><h2>Geometri Kecil</h2><p>Sepuluh puzzle orisinal bertema pola dan bentuk. Selesaikan seluruh set untuk membuka kartu ilustrasi.</p><strong>{{ completeCount }} / 10 selesai</strong></div>
    </section>
    <section class="level-grid" aria-label="Level koleksi">
      <article v-for="level in CARD_COLLECTION_LEVELS" :key="level.id" class="level-card">
        <span class="level-number">{{ String(level.id).padStart(2, '0') }}</span>
        <div><h3>{{ level.title }}</h3><p>{{ level.difficulty }}</p></div>
        <span v-if="progress.completedLevels.includes(level.id)" class="level-status" aria-label="Selesai">✓</span>
        <button class="secondary-button" type="button" @click="play(level.id, level.difficulty)">{{ progress.completedLevels.includes(level.id) ? 'Main lagi' : 'Main' }}</button>
      </article>
    </section>
    <section v-if="unlocked" class="reward-card" aria-label="Kartu ilustrasi terbuka">
      <div class="reward-art" aria-hidden="true"><svg viewBox="0 0 240 150"><path d="M34 126 68 61l22 40 30-66 52 91Z"/><path d="M45 126h146M77 99l13 2 30-66M120 35l15 32 13-2M180 126V90l-18-18"/><circle cx="185" cy="33" r="17"/></svg></div>
      <p class="eyebrow">KARTU TERBUKA</p><h2>Penjaga Pola</h2><p>Hadiah ilustrasi koleksi Geometri Kecil berhasil dibuka.</p>
    </section>
  </main>
</template>

<style scoped>
.collection-page { display: grid; gap: 1rem; }
.collection-hero,.level-card,.reward-card { display: flex; align-items: center; gap: 1rem; padding: 1rem; border: 1px solid var(--color-line); border-radius: var(--radius-lg); background: var(--color-surface); box-shadow: var(--shadow-card); }
.collection-art { width: 8rem; flex: 0 0 8rem; padding: .8rem; border-radius: var(--radius-md); background: var(--color-accent-soft); }
.collection-art svg { display: block; width: 100%; fill: none; stroke: var(--color-accent); stroke-width: 4; stroke-linecap: round; stroke-linejoin: round; }
.collection-hero h2,.reward-card h2 { margin: .2rem 0; }
.collection-hero p { color: var(--color-ink-muted); }
.level-grid { display: grid; grid-template-columns: repeat(auto-fit,minmax(min(100%,17rem),1fr)); gap: .75rem; }
.level-card { min-width: 0; }
.level-card h3 { margin: 0; font-size: 1rem; }
.level-card p { margin: .2rem 0 0; color: var(--color-ink-muted); text-transform: capitalize; font-size: .85rem; }
.level-number { color: var(--color-accent); font-weight: 800; font-variant-numeric: tabular-nums; }
.level-status { color: var(--color-accent); font-size: 1.3rem; font-weight: 900; }
.level-card button { margin-left: auto; }
.reward-card { display: block; background: var(--color-accent-soft); }
.reward-art { width: min(100%,24rem); margin: 0 auto 1rem; padding: 1rem; border-radius: var(--radius-md); background: var(--color-surface); }
.reward-art svg { display: block; width: 100%; fill: none; stroke: var(--color-accent); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }
@media (max-width: 480px) { .collection-hero { align-items: flex-start; } .collection-art { width: 5rem; flex-basis: 5rem; } }
</style>
