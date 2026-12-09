<script setup lang="ts">
defineProps<{
  canUndo: boolean
  canRedo: boolean
  canErase: boolean
  notesMode: boolean
  canHint: boolean
  canSurrender?: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  undo: []
  redo: []
  erase: []
  toggleNotes: []
  hint: []
  surrender: []
}>()
</script>

<template>
  <div class="action-toolbar" :class="{ 'has-surrender': canSurrender }" role="toolbar" aria-label="Alat permainan">
    <button
      type="button"
      class="tool-button"
      title="Urungkan langkah"
      aria-label="Urungkan langkah"
      :disabled="disabled || !canUndo"
      @click="emit('undo')"
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 14 4 9l5-5M4 9h9a7 7 0 0 1 7 7v3" /></svg><span class="sr-only">Urungkan</span>
    </button>
    <button
      type="button"
      class="tool-button"
      title="Ulangi langkah"
      aria-label="Ulangi langkah"
      :disabled="disabled || !canRedo"
      @click="emit('redo')"
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m15 14 5-5-5-5m5 5h-9a7 7 0 0 0-7 7v3" /></svg><span class="sr-only">Ulangi</span>
    </button>
    <button
      type="button"
      class="tool-button"
      title="Hapus isi sel"
      aria-label="Hapus isi sel"
      :disabled="disabled || !canErase"
      @click="emit('erase')"
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m4 7 9-4 8 14-9 4L4 7Zm4 5 4-2m-1 8 4-2M3 21h18" /></svg><span class="sr-only">Hapus</span>
    </button>
    <button
      type="button"
      class="tool-button"
      title="Catatan kandidat"
      aria-label="Catatan kandidat"
      :class="{ 'is-active': notesMode }"
      :aria-pressed="notesMode"
      :disabled="disabled"
      @click="emit('toggleNotes')"
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m4 16-.8 5 5-.8L20 8.4 15.6 4 4 16Z"/><path d="m13.8 5.8 4.4 4.4M4 20h16"/></svg><span class="sr-only">Catatan {{ notesMode ? 'Aktif' : 'Mati' }}</span>
      <span v-if="notesMode" class="mode-indicator" aria-hidden="true"></span>
    </button>
    <button
      type="button"
      class="tool-button"
      title="Minta petunjuk"
      aria-label="Minta petunjuk"
      :disabled="disabled || !canHint"
      @click="emit('hint')"
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 18h6m-5 3h4m-2-20a7 7 0 0 0-4 12.7c.6.4 1 1.1 1 1.8h6c0-.7.4-1.4 1-1.8A7 7 0 0 0 12 1Z"/></svg><span class="sr-only">Petunjuk</span>
    </button>
    <button
      v-if="canSurrender"
      type="button"
      class="tool-button surrender-button"
      title="Menyerah dari permainan"
      aria-label="Menyerah dari permainan"
      :disabled="disabled"
      @click="emit('surrender')"
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 21V4m0 1c5-4 9 4 14 0v10c-5 4-9-4-14 0" /></svg>
      <span class="sr-only">Menyerah</span>
    </button>
  </div>
</template>

<style scoped>
.action-toolbar {
  display: grid;
  width: min(100%, 31rem);
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: clamp(0.25rem, 1vw, 0.45rem);
}

.action-toolbar.has-surrender {
  grid-template-columns: repeat(6, minmax(0, 1fr));
}

.tool-button {
  display: inline-flex;
  min-height: 2.75rem;
  position: relative;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.1rem;
  padding: 0.35rem 0.25rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-surface);
  color: var(--color-ink);
  font-size: 0.78rem;
  font-weight: 650;
  cursor: pointer;
}

.tool-button svg {
  width: 1.25rem;
  height: 1.25rem;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; }

.mode-indicator {
  position: absolute;
  top: .35rem;
  right: .35rem;
  width: .42rem;
  height: .42rem;
  border-radius: 50%;
  background: var(--color-accent);
}

.tool-button.is-active {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.tool-button:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

@media (max-width: 400px) {
  .action-toolbar {
    gap: 0.2rem;
  }

  .tool-button { min-height: 2.55rem; }
  .tool-button svg { width: 1.1rem; height: 1.1rem; }
}
</style>
