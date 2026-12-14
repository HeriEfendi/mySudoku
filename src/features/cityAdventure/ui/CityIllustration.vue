<script setup lang="ts">
import { computed } from 'vue'
import { classicDifficultyLabel } from '../../classic/api/classicGenerator'
import { cityLevelDifficulty } from '../api/cityCampaign'
import type { CityStory } from '../api/cityStories'
import { cityIllustrationUrl } from '../api/cityArtwork'

const props = withDefaults(
  defineProps<{
    city: CityStory
    completedLevels?: number[]
    revealedCount?: number
    interactive?: boolean
  }>(),
  {
    completedLevels: undefined,
    revealedCount: 0,
    interactive: false,
  },
)

const emit = defineEmits<{
  selectLevel: [level: number]
}>()

const tileOrder = Array.from({ length: 50 }, (_, index) => index).sort((a, b) => {
  const distance = (index: number) => {
    const row = Math.floor(index / 10)
    const col = index % 10
    return Math.abs(row - 2) + Math.abs(col - 4.5)
  }
  return distance(a) - distance(b) || a - b
})

const completedSet = computed(() => {
  if (props.completedLevels !== undefined) {
    return new Set(props.completedLevels.filter((level) => Number.isInteger(level) && level >= 1 && level <= 50))
  }
  const openIndexes = tileOrder.slice(0, Math.max(0, Math.min(50, props.revealedCount)))
  return new Set(openIndexes.map((index) => index + 1))
})

const displayCount = computed(() => completedSet.value.size)
const illustration = computed(() => cityIllustrationUrl(props.city.id) ?? '')

function levelLabel(level: number): string {
  const difficulty = classicDifficultyLabel(cityLevelDifficulty(level))
  return `Level ${level} (${difficulty}), ${completedSet.value.has(level) ? 'selesai' : 'siap dimainkan'}`
}
</script>

<template>
  <figure class="city-illustration" :aria-label="`Ilustrasi ${city.name} dengan ${city.landmark}`">
    <img v-if="illustration" :src="illustration" :alt="`${city.landmark}, ${city.name}`" />
    <div v-else class="art-placeholder" role="img" :aria-label="`Ilustrasi ${city.name} belum ditambahkan`">
      <span aria-hidden="true">✦</span>
      <strong>{{ city.landmark }}</strong>
      <small>{{ city.name }} · Ilustrasi belum tersedia</small>
    </div>
    <div
      v-if="interactive"
      class="piece-cover is-interactive"
      role="group"
      :aria-label="`Keping level ${city.name}`"
    >
      <button
        v-for="level in 50"
        :key="level"
        type="button"
        class="piece-tile"
        :class="{ 'is-open': completedSet.has(level) }"
        :aria-label="levelLabel(level)"
        @click="emit('selectLevel', level)"
      >
        <span v-if="!completedSet.has(level)" class="piece-number">{{ level }}</span>
        <span v-else class="piece-badge" aria-hidden="true">✓</span>
      </button>
    </div>
    <div v-else class="piece-cover" aria-hidden="true">
      <span v-for="piece in 50" :key="piece" :class="{ 'is-open': completedSet.has(piece) }"></span>
    </div>
    <figcaption>
      <span class="caption-title">{{ city.landmark }} <span aria-hidden="true">·</span> {{ city.name }}</span>
      <span class="caption-progress" :aria-label="`${displayCount} dari 50 keping terbuka`">
        <span class="progress-track" aria-hidden="true"><span :style="{ width: `${(displayCount / 50) * 100}%` }"></span></span>
        <strong>{{ displayCount }}<span>/50</span></strong>
      </span>
    </figcaption>
  </figure>
</template>

<style scoped>
.city-illustration { position: relative; overflow: hidden; margin: 0; border-radius: 1rem; background: var(--color-surface-muted); box-shadow: var(--shadow-card); }
.city-illustration img { display: block; width: 100%; aspect-ratio: 8 / 5; object-fit: cover; }
.art-placeholder { display: grid; aspect-ratio: 8 / 5; align-content: center; justify-items: center; gap: .65rem; padding: 1rem; background: linear-gradient(145deg,var(--color-accent-soft),var(--color-surface-muted)); color: var(--color-ink-muted); text-align: center; }
.art-placeholder span { color: var(--color-accent); font-size: 2rem; }
.piece-cover { position: absolute; inset: 0 0 4.1rem; display: grid; grid-template-columns: repeat(10, minmax(0, 1fr)); grid-template-rows: repeat(5, minmax(0, 1fr)); pointer-events: none; }
.piece-cover.is-interactive { pointer-events: auto; }
.piece-cover > span,
.piece-tile { background: rgb(24 45 50 / 90%); border: 1px solid rgb(221 239 234 / 28%); transition: opacity 220ms ease, background-color 160ms ease, border-color 160ms ease; }
.piece-tile { display: grid; place-items: center; min-width: 0; min-height: 0; padding: 0; border-radius: 0; color: #edf4f2; font-size: clamp(0.66rem, 2.3vw, 0.9rem); font-weight: 700; font-variant-numeric: tabular-nums; }
.piece-tile:hover:not(.is-open),
.piece-tile:focus-visible:not(.is-open) { background: rgb(23 111 104 / 94%); border-color: #84d0c0; z-index: 1; }
.piece-tile:focus-visible { outline: 2px solid var(--color-focus-ring); outline-offset: -2px; z-index: 2; }
.piece-tile.is-open { background: transparent; border-color: rgb(255 255 255 / 14%); color: transparent; }
.piece-tile.is-open:hover,
.piece-tile.is-open:focus-visible { background: rgb(20 35 38 / 48%); color: #edf4f2; }
.piece-cover > span.is-open { opacity: 0; }
figcaption { display: flex; align-items: center; justify-content: space-between; gap: .8rem; min-height: 4.1rem; padding: .65rem .85rem; background: var(--color-surface); color: var(--color-ink); font-size: .88rem; font-weight: 700; }
.caption-title { min-width: 0; }
.caption-title span { color: var(--color-ink-muted); }
.caption-progress { display: flex; flex: 0 0 auto; align-items: center; gap: .5rem; color: var(--color-accent); font-variant-numeric: tabular-nums; }
.caption-progress strong span { color: var(--color-ink-muted); font-size: .76rem; font-weight: 600; }
.progress-track { width: clamp(2.5rem, 10vw, 5rem); height: .38rem; overflow: hidden; border-radius: 99px; background: var(--color-surface-muted); }
.progress-track > span { display: block; height: 100%; border-radius: inherit; background: var(--color-accent); transition: width 180ms ease; }
@media (max-width: 420px) { figcaption { gap: .45rem; padding: .6rem; font-size: .78rem; } .progress-track { width: 2.5rem; } }
</style>
