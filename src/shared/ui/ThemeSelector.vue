<script setup lang="ts">
import { computed } from 'vue'
import type { ThemePreference } from '../theme/themePreference'

const props = defineProps<{
  modelValue: ThemePreference
  systemPrefersDark: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: ThemePreference]
}>()

const options = computed(() => [
  {
    value: 'system' as const,
    label: 'Ikuti Sistem',
    hint: props.systemPrefersDark ? 'Saat ini gelap' : 'Saat ini terang',
  },
  {
    value: 'light' as const,
    label: 'Terang',
    hint: 'Latar terang kontras tinggi',
  },
  {
    value: 'dark' as const,
    label: 'Gelap',
    hint: 'Nyaman di ruang redup',
  },
])
</script>

<template>
  <div class="theme-selector" role="radiogroup" aria-label="Pilih tema tampilan">
    <button
      v-for="option in options"
      :key="option.value"
      type="button"
      role="radio"
      class="theme-option"
      :class="{ 'is-active': modelValue === option.value }"
      :aria-checked="modelValue === option.value"
      :disabled="disabled"
      @click="emit('update:modelValue', option.value)"
    >
      <span class="option-title">{{ option.label }}</span>
      <small class="option-hint">{{ option.hint }}</small>
    </button>
  </div>
</template>

<style scoped>
.theme-selector {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(9.5rem, 1fr));
  gap: 0.65rem;
}

.theme-option {
  display: grid;
  gap: 0.2rem;
  padding: 0.75rem 0.85rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  color: var(--color-ink);
  text-align: left;
}

.theme-option.is-active {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.option-title {
  font-weight: 700;
}

.option-hint {
  color: var(--color-ink-muted);
  font-size: 0.75rem;
}
</style>
