<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import SudokuCell from './SudokuCell.vue'
import type { KillerCageDto } from '../../features/killer/api/KillerCageDto'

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
    cages?: KillerCageDto[]
    variant?: 'classic' | 'sudoku-x' | 'hyper'
  }>(),
  {
    notes: () => [],
    conflictingIndices: () => [],
    wrongIndices: () => [],
    disabled: false,
    cages: () => [],
    variant: 'classic',
  },
)

const emit = defineEmits<{
  select: [index: number]
}>()

const boardElement = ref<HTMLElement | null>(null)
const cageMap = computed(() => {
  const map = Array.from({ length: 81 }, () => -1)
  props.cages.forEach((cage, cageIndex) => cage.cells.forEach((cell) => { map[cell] = cageIndex }))
  return map
})

const cageBorderPaths = computed(() => {
  const horizontal = new Map<number, Set<number>>()
  const vertical = new Map<number, Set<number>>()
  const add = (map: Map<number, Set<number>>, line: number, segment: number) => {
    const segments = map.get(line) ?? new Set<number>()
    segments.add(segment)
    map.set(line, segments)
  }
  for (let index = 0; index < 81; index++) {
    const cage = cageMap.value[index] ?? -1
    if (cage < 0) continue
    const row = Math.floor(index / 9)
    const col = index % 9
    if (row > 0 && cageMap.value[index - 9] !== cage && row !== 3 && row !== 6) add(horizontal, row, col)
    if (row < 8 && cageMap.value[index + 9] !== cage && row + 1 !== 3 && row + 1 !== 6) add(horizontal, row + 1, col)
    if (col > 0 && cageMap.value[index - 1] !== cage && col !== 3 && col !== 6) add(vertical, col, row)
    if (col < 8 && cageMap.value[index + 1] !== cage && col + 1 !== 3 && col + 1 !== 6) add(vertical, col + 1, row)
  }
  const paths: string[] = []
  const inset = 0.07
  const joinsBoxLine = (coordinate: number) => coordinate === 3 || coordinate === 6
  for (const [line, segments] of horizontal) {
    const sorted = [...segments].sort((a, b) => a - b)
    if (sorted.length === 0) continue
    let start = sorted[0]!
    let end = start
    const pushRun = (runStart: number, runEnd: number) => {
      const y = Number((line + inset).toFixed(2))
      if (joinsBoxLine(runStart)) paths.push(`M ${runStart} ${line} V ${y}`)
      else paths.push(`M ${runStart} ${y} v ${inset}`)
      paths.push(`M ${runStart} ${y} H ${runEnd + 1}`)
      if (joinsBoxLine(runEnd + 1)) paths.push(`M ${runEnd + 1} ${y} V ${line}`)
      else paths.push(`M ${runEnd + 1} ${y} v ${inset}`)
    }
    for (const segment of sorted.slice(1)) {
      if (segment === end + 1 && !joinsBoxLine(segment)) end = segment
      else { pushRun(start, end); start = segment; end = segment }
    }
    pushRun(start, end)
  }
  for (const [line, segments] of vertical) {
    const sorted = [...segments].sort((a, b) => a - b)
    if (sorted.length === 0) continue
    let start = sorted[0]!
    let end = start
    const pushRun = (runStart: number, runEnd: number) => {
      const x = Number((line + inset).toFixed(2))
      if (joinsBoxLine(runStart)) paths.push(`M ${line} ${runStart} H ${x}`)
      else paths.push(`M ${x} ${runStart} h ${inset}`)
      paths.push(`M ${x} ${runStart} V ${runEnd + 1}`)
      if (joinsBoxLine(runEnd + 1)) paths.push(`M ${x} ${runEnd + 1} H ${line}`)
      else paths.push(`M ${x} ${runEnd + 1} h ${inset}`)
    }
    for (const segment of sorted.slice(1)) {
      if (segment === end + 1 && !joinsBoxLine(segment)) end = segment
      else { pushRun(start, end); start = segment; end = segment }
    }
    pushRun(start, end)
  }
  return paths
})

function cageTarget(index: number): number | null {
  const cageIndex = cageMap.value[index] ?? -1
  if (cageIndex < 0) return null
  const cage = props.cages[cageIndex]
  if (!cage || cage.cells.length === 0) return null
  return Math.min(...cage.cells) === index ? cage.targetSum : null
}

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

const boardLabel = computed(() => {
  if (props.variant === 'sudoku-x') return 'Papan Sudoku X 9 kali 9; kedua diagonal juga harus berisi angka 1 sampai 9 tanpa pengulangan'
  if (props.variant === 'hyper') return 'Papan Hyper Sudoku 9 kali 9; empat region tambahan juga harus berisi angka 1 sampai 9 tanpa pengulangan'
  return 'Papan Sudoku 9 kali 9'
})

function isRelated(index: number): boolean {
  if (props.selectedIndex === null) return false
  const selectedRow = Math.floor(props.selectedIndex / 9)
  const selectedColumn = props.selectedIndex % 9
  const row = Math.floor(index / 9)
  const column = index % 9

  const diagonalRelated = props.variant === 'sudoku-x' && (
    (selectedRow === selectedColumn && row === column) ||
    (selectedRow + selectedColumn === 8 && row + column === 8)
  )
  const inHyperRegion = (r: number, c: number) =>
    ((r >= 1 && r <= 3) || (r >= 5 && r <= 7)) &&
    ((c >= 1 && c <= 3) || (c >= 5 && c <= 7))
  const hyperRelated = props.variant === 'hyper' && inHyperRegion(selectedRow, selectedColumn) &&
    inHyperRegion(row, column) && Math.floor((selectedRow - 1) / 4) === Math.floor((row - 1) / 4) &&
    Math.floor((selectedColumn - 1) / 4) === Math.floor((column - 1) / 4)

  return (
    index !== props.selectedIndex &&
    (diagonalRelated || hyperRelated || row === selectedRow ||
      column === selectedColumn ||
      (Math.floor(row / 3) === Math.floor(selectedRow / 3) &&
        Math.floor(column / 3) === Math.floor(selectedColumn / 3)))
  )
}

function isSpecialRegion(index: number): boolean {
  const row = Math.floor(index / 9)
  const column = index % 9
  if (props.variant === 'sudoku-x') return row === column || row + column === 8
  if (props.variant === 'hyper') {
    return ((row >= 1 && row <= 3) || (row >= 5 && row <= 7)) &&
      ((column >= 1 && column <= 3) || (column >= 5 && column <= 7))
  }
  return false
}

function specialRegionLabel(index: number): string {
  if (!isSpecialRegion(index)) return ''
  if (props.variant === 'sudoku-x') return 'diagonal utama'
  if (props.variant === 'hyper') return 'region tambahan'
  return ''
}

const hyperRegions = [
  { x: 1, y: 1 },
  { x: 5, y: 1 },
  { x: 1, y: 5 },
  { x: 5, y: 5 },
] as const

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
    :aria-label="boardLabel"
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
      :cage-target="cageTarget(index)"
      :special-region="isSpecialRegion(index)"
      :special-region-label="specialRegionLabel(index)"
      @select="emit('select', $event)"
    />
    <svg
      v-if="variant === 'sudoku-x'"
      class="variant-overlay variant-diagonal-overlay"
      viewBox="0 0 9 9"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <line x1="0" y1="0" x2="9" y2="9" />
      <line x1="9" y1="0" x2="0" y2="9" />
    </svg>
    <svg
      v-else-if="variant === 'hyper'"
      class="variant-overlay variant-hyper-overlay"
      viewBox="0 0 9 9"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <rect
        v-for="(region, regionIndex) in hyperRegions"
        :key="regionIndex"
        :x="region.x"
        :y="region.y"
        width="3"
        height="3"
      />
    </svg>
    <svg v-if="cages.length" class="cage-overlay" viewBox="0 0 9 9" preserveAspectRatio="none" aria-hidden="true">
      <path v-for="(path, index) in cageBorderPaths" :key="index" :d="path" />
    </svg>
  </div>
</template>

<style scoped>
.sudoku-board {
  position: relative;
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

.cage-overlay,
.variant-overlay { position: absolute; inset: 0; z-index: 2; width: 100%; height: 100%; overflow: visible; pointer-events: none; }
.cage-overlay path { fill: none; stroke: var(--color-ink-muted); stroke-width: 1.5px; stroke-dasharray: 5px 4px; stroke-linecap: butt; vector-effect: non-scaling-stroke; }
.variant-diagonal-overlay line { stroke: color-mix(in srgb, var(--color-accent) 42%, transparent); stroke-width: 2px; stroke-dasharray: 6px 5px; vector-effect: non-scaling-stroke; }
.variant-hyper-overlay rect { fill: none; stroke: color-mix(in srgb, var(--color-accent) 48%, transparent); stroke-width: 2px; vector-effect: non-scaling-stroke; }

.sudoku-board[aria-disabled='true'] {
  opacity: 0.72;
}
</style>
