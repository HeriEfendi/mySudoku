<script setup lang="ts">
import { computed } from 'vue'
import type { CityStory } from '../api/cityStories'
import { cityIllustrationUrl } from '../api/cityArtwork'

const props = withDefaults(defineProps<{ city: CityStory; revealedCount?: number }>(), { revealedCount: 0 })
const tileOrder = Array.from({ length: 50 }, (_, index) => index).sort((a, b) => {
  const distance = (index: number) => {
    const row = Math.floor(index / 10)
    const col = index % 10
    return Math.abs(row - 2) + Math.abs(col - 4.5)
  }
  return distance(a) - distance(b) || a - b
})
const revealed = computed(() => new Set(tileOrder.slice(0, Math.max(0, Math.min(50, props.revealedCount)))))
const illustration = computed(() => cityIllustrationUrl(props.city.id) ?? '')
</script>

<template>
  <figure class="city-illustration" :aria-label="`Ilustrasi ${city.name} dengan ${city.landmark}`">
    <img v-if="illustration" :src="illustration" :alt="`${city.landmark}, ${city.name}`" />
    <div v-else class="art-placeholder" role="img" :aria-label="`Ilustrasi ${city.name} belum ditambahkan`">
      <span aria-hidden="true">✦</span>
      <strong>{{ city.landmark }}</strong>
      <small>{{ city.name }} · Ilustrasi belum tersedia</small>
    </div>
    <div class="piece-cover" aria-hidden="true">
      <span v-for="piece in 50" :key="piece" :class="{ 'is-open': revealed.has(piece - 1) }"></span>
    </div>
    <figcaption>{{ city.landmark }} · {{ city.name }}</figcaption>
  </figure>
</template>

<style scoped>
.city-illustration { position: relative; overflow: hidden; margin: 0; border-radius: var(--radius-lg); background: var(--color-surface-muted); }
.city-illustration img { display: block; width: 100%; aspect-ratio: 8 / 5; object-fit: cover; }
.art-placeholder { display: grid; aspect-ratio: 8 / 5; align-content: center; justify-items: center; gap: .65rem; padding: 1rem; background: linear-gradient(145deg,var(--color-accent-soft),var(--color-surface-muted)); color: var(--color-ink-muted); text-align: center; }
.art-placeholder span { color: var(--color-accent); font-size: 2rem; }
.piece-cover { position: absolute; inset: 0 0 2.5rem; display: grid; grid-template-columns: repeat(10,1fr); grid-template-rows: repeat(5,1fr); pointer-events: none; }
.piece-cover span { background: rgb(24 45 50 / 94%); border: 1px solid rgb(221 239 234 / 30%); transition: opacity 250ms ease; }
.piece-cover span.is-open { opacity: 0; }
figcaption { padding: .65rem .8rem; color: var(--color-ink-muted); font-size: .85rem; font-weight: 700; }
</style>
