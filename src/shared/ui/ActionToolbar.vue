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
  <div class="action-toolbar" role="toolbar" aria-label="Alat permainan">
    <button
      type="button"
      class="tool-button"
      title="Urungkan langkah"
      aria-label="Urungkan langkah"
      :disabled="disabled || !canUndo"
      @click="emit('undo')"
    >
      Urungkan
    </button>
    <button
      type="button"
      class="tool-button"
      title="Ulangi langkah"
      aria-label="Ulangi langkah"
      :disabled="disabled || !canRedo"
      @click="emit('redo')"
    >
      Ulangi
    </button>
    <button
      type="button"
      class="tool-button"
      title="Hapus isi sel"
      aria-label="Hapus isi sel"
      :disabled="disabled || !canErase"
      @click="emit('erase')"
    >
      Hapus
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
      Catatan <span class="mode-badge">{{ notesMode ? 'Aktif' : 'Mati' }}</span>
    </button>
    <button
      type="button"
      class="tool-button"
      title="Minta petunjuk"
      aria-label="Minta petunjuk"
      :disabled="disabled || !canHint"
      @click="emit('hint')"
    >
      Petunjuk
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
      <span class="surrender-label">Menyerah</span>
    </button>
  </div>
</template>

<style scoped>
.action-toolbar {
  display: grid;
  width: min(100%, 31rem);
  grid-template-columns: repeat(auto-fit, minmax(4.4rem, 1fr));
  gap: 0.35rem;
}

.tool-button {
  display: inline-flex;
  min-height: 2.75rem;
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
}

.surrender-button svg {
  width: 1.1rem;
  height: 1.1rem;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.surrender-label { font-size: .68rem; }

.tool-button.is-active {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.tool-button:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

.mode-badge {
  font-size: 0.62rem;
  font-weight: 700;
  color: var(--color-ink-muted);
}

.tool-button.is-active .mode-badge {
  color: var(--color-accent);
}

@media (max-width: 400px) {
  .action-toolbar {
    gap: 0.2rem;
  }

  .tool-button {
    font-size: 0.7rem;
  }
}
</style>
