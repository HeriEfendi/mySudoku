<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    result: 'win' | 'surrender' | 'timeout' | 'mistakes'
    time: string
    hints: number
    actionLabel?: string
  }>(),
  {
    actionLabel: 'Main puzzle baru',
  },
)
const emit = defineEmits<{ newGame: []; dismiss: [] }>()
const dialog = ref<HTMLDialogElement | null>(null)
const titleId = useId()
const title = computed(() => ({ win: 'Selamat, kamu berhasil!', surrender: 'Permainan dihentikan', timeout: 'Waktu tantangan habis', mistakes: 'Kesempatan habis' })[props.result])
const message = computed(() => ({ win: 'Puzzle berhasil diselesaikan. Hebat!', surrender: 'Permainan dihentikan dan progres ini disimpan. Kamu bisa memulai puzzle baru.', timeout: 'Waktu habis. Percobaan ini telah berakhir.', mistakes: 'Kamu sudah membuat tiga kesalahan. Permainan ini berakhir.' })[props.result])

watch(() => props.open, (open) => {
  if (!dialog.value) return
  if (open && !dialog.value.open) {
    if (typeof dialog.value.showModal === 'function') dialog.value.showModal()
    else dialog.value.setAttribute('open', '')
  } else if (!open && dialog.value.open) {
    if (typeof dialog.value.close === 'function') dialog.value.close()
    else dialog.value.removeAttribute('open')
  }
}, { flush: 'post', immediate: true })

function close() { emit('dismiss') }
</script>

<template>
  <dialog ref="dialog" class="result-dialog" :aria-labelledby="titleId" @cancel.prevent="close">
    <div v-if="result === 'win'" class="result-icon" aria-hidden="true">
      <svg viewBox="0 0 96 96" role="presentation"><path d="M28 14h40v13c0 19-8 31-20 35-12-4-20-16-20-35V14Z"/><path d="M28 23H13v8c0 13 8 20 19 21M68 23h15v8c0 13-8 20-19 21M48 62v14m-16 7h32M39 76h18"/><path d="m48 23 3.5 7 7.5 1-5.5 5.2 1.3 7.3-6.8-3.7-6.8 3.7 1.3-7.3-5.5-5.2 7.5-1L48 23Z" class="trophy-star"/></svg>
    </div>
    <div v-else class="result-icon small-icon" aria-hidden="true">{{ result === 'surrender' ? '🏳️' : result === 'mistakes' ? '⚠️' : '⏱️' }}</div>
    <p class="eyebrow">HASIL PERMAINAN</p>
    <h1 :id="titleId" class="result-title">{{ title }}</h1>
    <p class="result-message">{{ message }}</p>
    <p class="result-meta">Waktu: <strong>{{ time }}</strong> · Petunjuk: <strong>{{ hints }}</strong></p>
    <div class="result-actions">
      <button type="button" class="secondary-button" autofocus @click="close">Tutup</button>
      <button type="button" class="primary-button" @click="emit('newGame')">{{ actionLabel }}</button>
    </div>
  </dialog>
</template>

<style scoped>
.result-dialog { width: min(92vw, 29rem); padding: 1.6rem; border: 1px solid var(--color-line); border-radius: var(--radius-lg); background: var(--color-surface); color: var(--color-ink); box-shadow: var(--shadow-card); text-align: center; }
.result-dialog::backdrop { background: rgb(12 18 31 / 58%); backdrop-filter: blur(3px); }
.result-icon { width: 6rem; height: 6rem; margin: 0 auto .7rem; display: grid; place-items: center; border-radius: 50%; background: var(--color-accent-soft); color: var(--color-accent); }
.result-icon svg { width: 4.5rem; fill: none; stroke: currentColor; stroke-width: 4; stroke-linecap: round; stroke-linejoin: round; }
.result-icon svg .trophy-star { fill: currentColor; stroke-width: 1; }
.small-icon { font-size: 3rem; }
.result-title { margin: .25rem 0 .5rem; font-size: 1.45rem; }
.result-message, .result-meta { color: var(--color-ink-muted); }
.result-actions { display: flex; justify-content: center; flex-wrap: wrap; gap: .65rem; margin-top: 1.25rem; }
.result-actions button { min-height: 2.7rem; padding: .55rem .9rem; border-radius: var(--radius-sm); font-weight: 700; }
.secondary-button { border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink); }
.primary-button { border: 0; background: var(--color-accent); color: var(--color-accent-ink); }
</style>
