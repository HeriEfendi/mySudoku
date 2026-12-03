<script setup lang="ts" generic="T extends string">
export interface DifficultyOption<K extends string> {
  value: K
  label: string
  hint?: string
}

defineProps<{
  options: DifficultyOption<T>[]
  modelValue: T
  disabled?: boolean
  ariaLabel?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: T]
}>()
</script>

<template>
  <div
    class="difficulty-picker"
    role="radiogroup"
    :aria-label="ariaLabel ?? 'Pilih tingkat kesulitan'"
  >
    <button
      v-for="option in options"
      :key="option.value"
      type="button"
      role="radio"
      class="difficulty-option"
      :class="{ 'is-selected': modelValue === option.value }"
      :aria-checked="modelValue === option.value"
      :disabled="disabled"
      @click="emit('update:modelValue', option.value)"
    >
      <span class="difficulty-label">{{ option.label }}</span>
      <small v-if="option.hint" class="difficulty-hint">{{ option.hint }}</small>
    </button>
  </div>
</template>

<style scoped>
.difficulty-picker {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(7.2rem, 1fr));
  gap: 0.5rem;
}

.difficulty-option {
  display: grid;
  min-height: 2.75rem;
  gap: 0.15rem;
  padding: 0.55rem 0.7rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-surface);
  color: var(--color-ink);
  text-align: left;
}

.difficulty-option.is-selected {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.difficulty-label {
  font-weight: 700;
}

.difficulty-hint {
  color: var(--color-ink-muted);
  font-size: 0.72rem;
}

.difficulty-option:disabled {
  cursor: not-allowed;
  opacity: 0.5;
}
</style>
