<script setup lang="ts">
import { computed } from 'vue'
import type { CityStory } from '../api/cityStories'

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
const palette = computed(() => `palette-${Math.floor(props.city.hue / 45) % 8}`)
</script>

<template>
  <figure class="city-illustration" :class="palette" :aria-label="`Ilustrasi ${city.name} dengan ${city.landmark}`">
    <svg viewBox="0 0 320 200" role="img" :aria-label="`${city.landmark}, ${city.name}`">
      <rect x="0" y="0" width="320" height="200" class="sky" />
      <circle cx="257" cy="42" r="22" class="sun" />
      <path d="M0 142 47 92l39 42 43-64 54 70 42-47 53 49 42-32v90H0Z" class="mountains" />
      <path d="M0 160q48-15 96 0t96 0 128 0v40H0Z" class="water" />
      <g class="city-buildings">
        <path d="M18 151V98h24v53m8 0v-36h31v36m13 0V87h23v64m9 0v-29h29v29m7 0V94h31v57m12 0v-38h24v38m8 0V86h21v65m8 0v-28h31v28" />
        <path d="M20 105h20m-20 12h20m36-1H52m58-17H96m36 26h29m36-25h-26m60 12h-24m66-16h-19" class="building-windows" />
      </g>
      <g class="landmark">
        <g v-if="city.artwork === 'obelisk'"><path d="m143 44 9-17 9 17v88h-18Z"/><path d="M136 132h32v7h-32Zm-8 7h48v8h-48Z"/><circle cx="152" cy="22" r="4" class="glow"/></g>
        <g v-else-if="city.artwork === 'tower'"><path d="m148 135 6-104 6 104Zm-9-76h30m-29 35h28m-28 29h27"/><path d="M140 135h29v8h-29Z"/></g>
        <g v-else-if="city.artwork === 'temple'"><path d="M128 75h48l-24-25Zm-10 9h68l-34-16Zm10 7v45m15-45v45m15-45v45m15-45v45m-53 0h47v9h-47Z"/></g>
        <g v-else-if="city.artwork === 'palace'"><path d="M119 82h66l-33-22Zm-8 8h82l-41-16Zm10 8h62v42h-62Zm-8 42h78v8h-78Z"/><path d="M131 106h12v13h-12m17-13h12v13h-12m17-13h12v13h-12"/></g>
        <g v-else-if="city.artwork === 'harbour'"><path d="M113 132V72h24v60m5 0V54h29v78m5 0V83h30v49m-107 0h116v8H109Z"/><path d="M151 54V34h29v20m-20-20 6-13 7 13"/></g>
        <g v-else-if="city.artwork === 'gate'"><path d="M116 135V84h73v51m-65-1v-29a11 11 0 0 1 22 0v29m10 0v-29a11 11 0 0 1 22 0v29m-67 0h73v9h-73Z"/><path d="M109 84h87l-43-19Z"/></g>
        <g v-else-if="city.artwork === 'cathedral'"><path d="M122 135V86h60v49m-72 0h84v9h-84Zm5-49V58l12 12 12-12v29m29 0V49l12 12 12-12v26"/><circle cx="152" cy="105" r="9"/></g>
        <g v-else-if="city.artwork === 'dome'"><path d="M117 135V91h70v44m-78 0h86v9h-86Zm13-44a34 34 0 0 1 68 0m-34-34v-9m-2 0h4"/><path d="M143 109a9 9 0 0 1 18 0v26h-18Z"/></g>
        <g v-else-if="city.artwork === 'bridge'"><path d="M95 126q57 26 114 0m-101-3V63m75 60V63m-82 0h89m-72 0-15 61m29-61-7 66m29-66 7 66m8-66 15 61"/><path d="M81 133h142v7H81Z"/></g>
        <g v-else-if="city.artwork === 'ruins'"><path d="M114 136V87a38 38 0 0 1 76 0v49m-67 0V94a10 10 0 0 1 20 0v42m9 0V94a10 10 0 0 1 20 0v42m-66 0h78v9h-78Z"/></g>
        <g v-else-if="city.artwork === 'mountain'"><path d="m94 136 38-56 17 24 23-42 53 74Zm45-68 10-13 10 13"/><path d="m147 104 7-9 8 10" class="snow"/></g>
        <g v-else-if="city.artwork === 'opera'"><path d="M108 132q10-48 31-59 1 35 18 59m-43 0q26-44 59-52-8 34 7 52m-44 0q29-31 61-32-3 18 12 32m-110 4h130v8H99Z"/></g>
        <g v-else-if="city.artwork === 'statue'"><path d="M143 58h18v10h-18Zm-4 12h27l8 17-8 13 4 34h-16l-4-23-5 23h-16l7-34-8-13Z"/><path d="M148 54V38h10v16m-5-16V27m-17 109h44v7h-44Z"/></g>
        <g v-else-if="city.artwork === 'pyramid'"><path d="m105 136 47-78 48 78Zm47-78v78m-25-39h51m-64 21h76"/></g>
        <g v-else-if="city.artwork === 'canal'"><path d="M111 136V79h25v57m6 0V61h24v75m6 0V83h27v53m-91 0h104v8H107Z"/><path d="M111 79h25l-3-14h-19Zm37-18h24l-3-14h-18Zm34 22h27l-3-14h-20Z"/></g>
        <g v-else-if="city.artwork === 'clock'"><path d="M131 136V54h42v82m-50 0h58v8h-58Z"/><circle cx="152" cy="78" r="13"/><path d="M152 68v11l8 4m-26-57h36l-18-14Z"/></g>
        <g v-else-if="city.artwork === 'sign'"><path d="M104 97h96v38h-96Z"/><path d="M114 97V77h13v20m8 0V69h13v28m9 0V74h13v23m9 0V65h13v32m-68 38 7 20m20-20 3 20m22-20-2 20m20-20-7 20"/><text x="152" y="123" text-anchor="middle">CITY</text></g>
        <g v-else><path d="M112 93h80v43h-80Zm-8 43h96v8h-96Z"/><path d="M106 93 152 65l46 28Zm14 14h8v17h-8m16-17h8v17h-8m16-17h8v17h-8"/></g>
      </g>
    </svg>
    <div class="piece-cover" aria-hidden="true">
      <span v-for="piece in 50" :key="piece" :class="{ 'is-open': revealed.has(piece - 1) }"></span>
    </div>
    <figcaption>{{ city.landmark }} · {{ city.name }}</figcaption>
  </figure>
</template>

<style scoped>
.city-illustration { position: relative; overflow: hidden; margin: 0; border-radius: var(--radius-lg); background: var(--color-surface-muted); }
.city-illustration svg { display: block; width: 100%; aspect-ratio: 8 / 5; }
.sky { fill: #cde9e6; }.sun { fill: #ffd889; }.mountains { fill: #7aa8a2; }.water { fill: #69aeb1; }
.city-buildings path { fill: #587b7c; stroke: #365b61; stroke-width: 2; }.city-buildings .building-windows { fill: none; stroke: #cbe5df; stroke-width: 2; }
.landmark { fill: #f2c777; stroke: #8b5f3d; stroke-width: 3; stroke-linejoin: round; stroke-linecap: round; }.landmark .glow { fill: #f8e4a4; }.landmark .snow { fill: #e8f3ee; }.landmark text { fill: #fff6d9; stroke: none; font-size: 12px; font-weight: 800; letter-spacing: 2px; }
.palette-0 .sky { fill: #d9e9f4; }.palette-0 .mountains { fill: #7ea4bd; }.palette-0 .water { fill: #70b2c4; }
.palette-1 .sky { fill: #f4dfcc; }.palette-1 .mountains { fill: #c79075; }.palette-1 .water { fill: #d59e87; }
.palette-2 .sky { fill: #e6e0f4; }.palette-2 .mountains { fill: #9c91bb; }.palette-2 .water { fill: #8dabc1; }
.palette-3 .sky { fill: #f3e8bd; }.palette-3 .mountains { fill: #a4a36d; }.palette-3 .water { fill: #78a89e; }
.palette-4 .sky { fill: #d8eee5; }.palette-4 .mountains { fill: #71a38d; }.palette-4 .water { fill: #65abb0; }
.palette-5 .sky { fill: #f3d7dc; }.palette-5 .mountains { fill: #bc7f8d; }.palette-5 .water { fill: #9a9fc2; }
.palette-6 .sky { fill: #d7e4ea; }.palette-6 .mountains { fill: #7899a6; }.palette-6 .water { fill: #689ab1; }
.palette-7 .sky { fill: #f0dfbd; }.palette-7 .mountains { fill: #b58e62; }.palette-7 .water { fill: #7ea79b; }
.piece-cover { position: absolute; inset: 0; display: grid; grid-template-columns: repeat(10,1fr); grid-template-rows: repeat(5,1fr); pointer-events: none; }
.piece-cover span { background: rgb(24 45 50 / 94%); border: 1px solid rgb(221 239 234 / 30%); transition: opacity 250ms ease; }
.piece-cover span.is-open { opacity: 0; }
figcaption { padding: .65rem .8rem; color: var(--color-ink-muted); font-size: .85rem; font-weight: 700; }
</style>
