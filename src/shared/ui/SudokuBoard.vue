<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import SudokuCell from './SudokuCell.vue'

const props = withDefaults(
  defineProps<{
    grid: number[]
    initialGrid: number[]
    notes?: number[][]
    selectedIndex: number | null
    activeDigit: number | null
    conflictingIndices?: number[]
    wrongIndices?: number[]
    disabled?: boolean
  }>(),
  {
    notes: () => [],
    conflictingIndices: () => [],
    wrongIndices: () => [],
    disabled: false,
  },
)

const emit = defineEmits<{
  select: [index: number]
}>()

const boardElement = ref<HTMLElement | null>(null)

watch(
  () => props.selectedIndex,
  async (index) => {
    if (index === null) return
    await nextTick()
    boardElement.value
      ?.querySelector<HTMLButtonElement>(`[data-cell-index="${index}"]`)
      ?.focus({ preventScroll: true })
  },
)

const highlightedDigit = computed<number | null>(() => {
  if (props.selectedIndex !== null) {
    const selectedValue = props.grid[props.selectedIndex] ?? 0
    if (selectedValue !== 0) {
      return selectedValue
    }
  }
  return props.activeDigit
})

function isRelated(index: number): boolean {
  if (props.selectedIndex === null) return false
  const selectedRow = Math.floor(props.selectedIndex / 9)
  const selectedColumn = props.selectedIndex % 9
  const row = Math.floor(index / 9)
  const column = index % 9

  return (
    index !== props.selectedIndex &&
    (row === selectedRow ||
      column === selectedColumn ||
      (Math.floor(row / 3) === Math.floor(selectedRow / 3) &&
        Math.floor(column / 3) === Math.floor(selectedColumn / 3)))
  )
}

function moveSelection(event: KeyboardEvent) {
  if (props.selectedIndex === null) return

  const row = Math.floor(props.selectedIndex / 9)
  const column = props.selectedIndex % 9
  let nextRow = row
  let nextColumn = column

  if (event.key === 'ArrowUp') nextRow = Math.max(0, row - 1)
  else if (event.key === 'ArrowDown') nextRow = Math.min(8, row + 1)
  else if (event.key === 'ArrowLeft') nextColumn = Math.max(0, column - 1)
  else if (event.key === 'ArrowRight') nextColumn = Math.min(8, column + 1)
  else return

  event.preventDefault()
  emit('select', nextRow * 9 + nextColumn)
}
</script>

<template>
  <div
    ref="boardElement"
    class="sudoku-board"
    role="grid"
    aria-label="Papan Sudoku 9 kali 9"
    :aria-disabled="disabled"
    @keydown="moveSelection"
  >
    <SudokuCell
      v-for="(_, index) in 81"
      :key="index"
      :index="index"
      :value="grid[index] ?? 0"
      :notes="notes[index] ?? []"
      :fixed="(initialGrid[index] ?? 0) !== 0"
      :selected="selectedIndex === index"
      :related="isRelated(index)"
      :matching="highlightedDigit !== null && (grid[index] ?? 0) === highlightedDigit"
      :highlighted-note-digit="highlightedDigit"
      :conflicting="conflictingIndices.includes(index)"
      :wrong="wrongIndices.includes(index)"
      :disabled="disabled"
      @select="emit('select', $event)"
    />
  </div>
</template>

<style scoped>
.sudoku-board {
  display: grid;
  width: min(100%, 31rem);
  grid-template-columns: repeat(9, minmax(0, 1fr));
  overflow: hidden;
  border: 2px solid var(--color-ink-muted);
  border-radius: 0.65rem;
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
  touch-action: manipulation;
}

.sudoku-board[aria-disabled='true'] {
  opacity: 0.72;
}
</style>
