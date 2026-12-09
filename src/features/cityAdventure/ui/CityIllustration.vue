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
    <figcaption>
      <span class="caption-title">{{ city.landmark }} <span aria-hidden="true">·</span> {{ city.name }}</span>
      <span class="caption-progress" :aria-label="`${revealedCount} dari 50 keping terbuka`">
        <span class="progress-track" aria-hidden="true"><span :style="{ width: `${(revealedCount / 50) * 100}%` }"></span></span>
        <strong>{{ revealedCount }}<span>/50</span></strong>
      </span>
    </figcaption>
  </figure>
</template>

<style scoped>
.city-illustration { position: relative; overflow: hidden; margin: 0; border-radius: 1rem; background: var(--color-surface-muted); box-shadow: var(--shadow-card); }
.city-illustration img { display: block; width: 100%; aspect-ratio: 8 / 5; object-fit: cover; }
.art-placeholder { display: grid; aspect-ratio: 8 / 5; align-content: center; justify-items: center; gap: .65rem; padding: 1rem; background: linear-gradient(145deg,var(--color-accent-soft),var(--color-surface-muted)); color: var(--color-ink-muted); text-align: center; }
.art-placeholder span { color: var(--color-accent); font-size: 2rem; }
.piece-cover { position: absolute; inset: 0 0 4.1rem; display: grid; grid-template-columns: repeat(10,1fr); grid-template-rows: repeat(5,1fr); pointer-events: none; }
.piece-cover span { background: rgb(24 45 50 / 94%); border: 1px solid rgb(221 239 234 / 30%); transition: opacity 250ms ease; }
.piece-cover span.is-open { opacity: 0; }
figcaption { display: flex; align-items: center; justify-content: space-between; gap: .8rem; min-height: 4.1rem; padding: .65rem .85rem; background: var(--color-surface); color: var(--color-ink); font-size: .88rem; font-weight: 700; }
.caption-title { min-width: 0; }
.caption-title span { color: var(--color-ink-muted); }
.caption-progress { display: flex; flex: 0 0 auto; align-items: center; gap: .5rem; color: var(--color-accent); font-variant-numeric: tabular-nums; }
.caption-progress strong span { color: var(--color-ink-muted); font-size: .76rem; font-weight: 600; }
.progress-track { width: clamp(2.5rem, 10vw, 5rem); height: .38rem; overflow: hidden; border-radius: 99px; background: var(--color-surface-muted); }
.progress-track > span { display: block; height: 100%; border-radius: inherit; background: var(--color-accent); transition: width 180ms ease; }
@media (max-width: 420px) { figcaption { gap: .45rem; padding: .6rem; font-size: .78rem; } .progress-track { width: 2.5rem; } }
</style>
