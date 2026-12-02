<script setup lang="ts">
defineProps<{
  index: number
  value: number
  fixed: boolean
  selected: boolean
  related: boolean
  matching: boolean
  conflicting: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  select: [index: number]
}>()
</script>

<template>
  <button
    type="button"
    role="gridcell"
    class="sudoku-cell"
    :class="{
      'is-fixed': fixed,
      'is-selected': selected,
      'is-related': related,
      'is-match': matching,
      'is-conflicting': conflicting,
      'box-right': index % 3 === 2 && index % 9 !== 8,
      'box-bottom': Math.floor(index / 9) % 3 === 2 && index < 72,
    }"
    :data-cell-index="index"
    :aria-label="`Baris ${Math.floor(index / 9) + 1}, kolom ${index % 9 + 1}, ${value === 0 ? 'kosong' : `angka ${value}`}${fixed ? ', angka awal terkunci' : ''}`"
    :aria-selected="selected"
    :tabindex="selected ? 0 : -1"
    :disabled="disabled"
    @click="emit('select', index)"
  >
    <span v-if="value !== 0">{{ value }}</span>
  </button>
</template>

<style scoped>
.sudoku-cell {
  display: grid;
  min-width: 0;
  aspect-ratio: 1;
  place-items: center;
  padding: 0;
  border: 0;
  border-right: 1px solid var(--color-line);
  border-bottom: 1px solid var(--color-line);
  border-radius: 0;
  background: var(--color-surface);
  color: var(--color-accent);
  font-size: clamp(0.82rem, 3.8vw, 1.55rem);
  font-weight: 600;
  line-height: 1;
  transition: background-color 100ms ease;
}

.sudoku-cell.is-fixed {
  color: var(--color-ink);
  font-weight: 750;
}

.sudoku-cell.is-related {
  background: var(--color-surface-muted);
}

.sudoku-cell.is-match {
  background: #d7e8f4;
  color: #1c5273;
}

.sudoku-cell.is-selected {
  position: relative;
  z-index: 1;
  background: #f4dfc9;
  box-shadow: inset 0 0 0 2px #b8673e;
  color: #57331f;
}

.sudoku-cell.is-conflicting {
  background: #f6d8d1;
  color: #8e2f20;
}

.sudoku-cell.box-right {
  border-right: 2px solid var(--color-ink-muted);
}

.sudoku-cell.box-bottom {
  border-bottom: 2px solid var(--color-ink-muted);
}
</style>
