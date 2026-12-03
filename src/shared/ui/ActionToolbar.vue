<script setup lang="ts">
defineProps<{
  canUndo: boolean
  canRedo: boolean
  canErase: boolean
  notesMode: boolean
  canHint: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  undo: []
  redo: []
  erase: []
  toggleNotes: []
  hint: []
}>()
</script>

<template>
  <div class="action-toolbar" role="toolbar" aria-label="Alat permainan">
    <button
      type="button"
      class="tool-button"
      :disabled="disabled || !canUndo"
      @click="emit('undo')"
    >
      Urungkan
    </button>
    <button
      type="button"
      class="tool-button"
      :disabled="disabled || !canRedo"
      @click="emit('redo')"
    >
      Ulangi
    </button>
    <button
      type="button"
      class="tool-button"
      :disabled="disabled || !canErase"
      @click="emit('erase')"
    >
      Hapus
    </button>
    <button
      type="button"
      class="tool-button"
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
      :disabled="disabled || !canHint"
      @click="emit('hint')"
    >
      Petunjuk
    </button>
  </div>
</template>

<style scoped>
.action-toolbar {
  display: grid;
  width: min(100%, 31rem);
  grid-template-columns: repeat(5, minmax(0, 1fr));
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
