<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    index: number
    value: number
    notes?: number[]
    fixed: boolean
    selected: boolean
    related: boolean
    matching: boolean
    conflicting: boolean
    wrong?: boolean
    highlightedNoteDigit?: number | null
    disabled?: boolean
    cageTarget?: number | null
    specialRegion?: boolean
    specialRegionLabel?: string
  }>(),
  {
    notes: () => [],
    wrong: false,
    highlightedNoteDigit: null,
    disabled: false,
    cageTarget: null,
    specialRegion: false,
    specialRegionLabel: '',
  },
)

const emit = defineEmits<{
  select: [index: number]
}>()

const accessibleLabel = computed(() => {
  const row = Math.floor(props.index / 9) + 1
  const col = (props.index % 9) + 1
  const valuePart =
    props.value !== 0
      ? `angka ${props.value}`
      : props.notes.length > 0
        ? `kosong, catatan ${props.notes.join(' ')}`
        : 'kosong'
  const lockPart = props.fixed ? ', angka awal terkunci' : ''
  const regionPart = props.specialRegionLabel ? `, ${props.specialRegionLabel}` : ''
  const conflictPart = props.conflicting ? ', konflik aturan' : ''
  const wrongPart = props.wrong ? ', jawaban belum tepat' : ''
  return `Baris ${row}, kolom ${col}, ${valuePart}${lockPart}${regionPart}${conflictPart}${wrongPart}`
})
</script>

<template>
  <button
    type="button"
    role="gridcell"
    class="sudoku-cell"
    :class="{
      'is-fixed': fixed,
      'is-user': !fixed && value !== 0,
      'is-selected': selected,
      'is-related': related,
      'is-match': matching,
      'is-conflicting': conflicting,
      'is-wrong': wrong,
      'box-right': index % 3 === 2 && index % 9 !== 8,
      'box-bottom': Math.floor(index / 9) % 3 === 2 && index < 72,
      'is-special-region': specialRegion,
    }"
    :data-cell-index="index"
    :aria-label="accessibleLabel"
    :aria-selected="selected"
    :aria-invalid="conflicting || wrong || undefined"
    :tabindex="selected ? 0 : -1"
    :disabled="disabled"
    @click="emit('select', index)"
  >
    <span v-if="cageTarget !== null" class="cage-target" aria-hidden="true">{{ cageTarget }}</span>
    <span v-if="value !== 0" class="cell-value">{{ value }}</span>
    <span v-else-if="notes.length > 0" class="cell-notes" aria-hidden="true">
      <span
        v-for="digit in 9"
        :key="digit"
        class="note-digit"
        :class="{
          'is-visible': notes.includes(digit),
          'is-highlighted': notes.includes(digit) && highlightedNoteDigit === digit,
        }"
      >
        {{ notes.includes(digit) ? digit : '' }}
      </span>
    </span>
    <span v-if="conflicting" class="status-mark conflict-mark" aria-hidden="true">!</span>
    <span v-else-if="wrong" class="status-mark wrong-mark" aria-hidden="true">×</span>
  </button>
</template>

<style scoped>
.sudoku-cell {
  position: relative;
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
  font-size: clamp(0.85rem, 3.8vw, 1.55rem);
  font-weight: 600;
  line-height: 1;
  transition: background-color 100ms ease;
}

.sudoku-cell.is-fixed {
  color: var(--color-ink);
  font-weight: 800;
}

.sudoku-cell.is-special-region {
  background-image: repeating-linear-gradient(135deg, transparent 0 5px, color-mix(in srgb, var(--color-accent) 10%, transparent) 5px 7px);
}

.sudoku-cell.is-related {
  background-color: var(--color-surface-muted);
}

.sudoku-cell.is-match {
  background-color: var(--color-match-bg);
  color: var(--color-match-ink);
}

.sudoku-cell.is-match .cell-value {
  text-decoration: underline;
  text-decoration-thickness: 2px;
  text-underline-offset: 3px;
}

.sudoku-cell.is-selected {
  z-index: 1;
  background-color: var(--color-selected-bg);
  box-shadow: inset 0 0 0 2.5px var(--color-selected-ring);
  color: var(--color-selected-ink);
}

.sudoku-cell.is-conflicting {
  background-color: var(--color-danger-soft);
  color: var(--color-danger);
}

.sudoku-cell.is-wrong {
  background-color: var(--color-danger-soft);
  box-shadow: inset 0 0 0 2px dashed var(--color-danger);
  color: var(--color-danger);
}

.sudoku-cell.box-right {
  border-right: 2px solid var(--color-ink-muted);
}

.sudoku-cell.box-bottom {
  border-bottom: 2px solid var(--color-ink-muted);
}

.cage-target { position: absolute; top: max(4px, 11%); left: max(5px, 12%); z-index: 2; padding: 0 1px; border-radius: 2px; color: var(--color-ink-muted); font-size: clamp(.42rem, 1.3vw, .6rem); font-weight: 800; line-height: 1; pointer-events: none; }

.cell-notes {
  display: grid;
  width: 100%;
  height: 100%;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  grid-template-rows: repeat(3, minmax(0, 1fr));
  padding: 2px;
  font-size: clamp(0.45rem, 1.35vw, 0.65rem);
  font-weight: 600;
  line-height: 1;
  color: var(--color-ink-muted);
}

.note-digit {
  display: grid;
  place-items: center;
}

.note-digit.is-highlighted {
  border-radius: 2px;
  background: var(--color-match-bg);
  color: var(--color-match-ink);
  font-weight: 800;
}

.status-mark {
  position: absolute;
  top: 2px;
  right: 3px;
  font-size: 0.6rem;
  font-weight: 900;
  line-height: 1;
  pointer-events: none;
}
</style>
