<script setup lang="ts">
import { computed } from 'vue'
import { formatDuration } from '../timer/formatDuration'

const props = withDefaults(
  defineProps<{
    seconds: number
    paused?: boolean
    label?: string
  }>(),
  {
    paused: false,
    label: 'Waktu',
  },
)

const formatted = computed(() => formatDuration(props.seconds))
</script>

<template>
  <div class="game-timer" :aria-label="`${label}: ${formatted}${paused ? ', dijeda' : ''}`">
    <span class="timer-label">{{ label }}</span>
    <strong class="timer-value">{{ formatted }}</strong>
    <span v-if="paused" class="timer-paused">Dijeda</span>
  </div>
</template>

<style scoped>
.game-timer {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.35rem 0.65rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-surface);
  font-variant-numeric: tabular-nums;
}

.timer-label {
  color: var(--color-ink-muted);
  font-size: 0.78rem;
}

.timer-value {
  color: var(--color-ink);
  font-size: 0.95rem;
}

.timer-paused {
  padding: 0.1rem 0.35rem;
  border-radius: 99px;
  background: var(--color-surface-muted);
  color: var(--color-ink-muted);
  font-size: 0.7rem;
  font-weight: 600;
}
</style>
