<script setup lang="ts">
defineProps<{
  counts: number[]
  activeDigit: number | null
  disabled?: boolean
}>()

const emit = defineEmits<{
  choose: [digit: number]
}>()
</script>

<template>
  <div class="number-pad" role="group" aria-label="Pilih angka">
    <button
      v-for="digit in 9"
      :key="digit"
      type="button"
      class="number-key"
      :class="{ 'is-active': activeDigit === digit }"
      :aria-label="`Angka ${digit}, ${counts[digit] ?? 0} terisi`"
      :aria-pressed="activeDigit === digit"
      :disabled="disabled"
      @click="emit('choose', digit)"
    >
      <span>{{ digit }}</span>
      <small>{{ counts[digit] ?? 0 }}</small>
    </button>
  </div>
</template>

<style scoped>
.number-pad {
  display: grid;
  width: min(100%, 31rem);
  grid-template-columns: repeat(9, minmax(0, 1fr));
  gap: clamp(0.22rem, 1vw, 0.5rem);
}

.number-key {
  display: grid;
  min-height: 3.15rem;
  place-items: center;
  gap: 0.15rem;
  padding: 0.35rem 0.1rem;
  border: 1px solid var(--color-line);
  border-radius: 0.55rem;
  background: var(--color-surface);
  color: var(--color-ink);
  font-size: clamp(0.95rem, 3.2vw, 1.25rem);
  font-weight: 700;
}

.number-key small {
  color: var(--color-ink-muted);
  font-size: 0.62rem;
  font-weight: 500;
}

.number-key.is-active {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.number-key:disabled {
  cursor: not-allowed;
  opacity: 0.5;
}

@media (max-width: 400px) {
  .number-pad {
    gap: 0.16rem;
  }

  .number-key {
    min-height: 2.65rem;
    border-radius: 0.4rem;
  }
}
</style>
