<script setup lang="ts">
withDefaults(
  defineProps<{
    kind?: 'info' | 'success' | 'error'
    message: string
    actionLabel?: string
  }>(),
  {
    kind: 'info',
    actionLabel: undefined,
  },
)

const emit = defineEmits<{
  action: []
}>()
</script>

<template>
  <div
    class="status-banner"
    :class="`is-${kind}`"
    :role="kind === 'error' ? 'alert' : 'status'"
  >
    <span class="banner-mark" aria-hidden="true">
      {{ kind === 'error' ? '!' : kind === 'success' ? '✓' : 'i' }}
    </span>
    <span class="banner-text">{{ message }}</span>
    <button
      v-if="actionLabel"
      type="button"
      class="banner-action"
      @click="emit('action')"
    >
      {{ actionLabel }}
    </button>
  </div>
</template>

<style scoped>
.status-banner {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  padding: 0.7rem 0.85rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-surface-muted);
  color: var(--color-ink);
  font-size: 0.86rem;
  line-height: 1.4;
}

.status-banner.is-success {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.status-banner.is-error {
  border-color: var(--color-danger);
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.banner-mark {
  display: grid;
  width: 1.35rem;
  height: 1.35rem;
  flex: 0 0 auto;
  place-items: center;
  border: 1px solid currentColor;
  border-radius: 50%;
  font-size: 0.75rem;
  font-weight: 800;
}

.banner-text {
  flex: 1 1 auto;
}

.banner-action {
  flex: 0 0 auto;
  min-height: 2.2rem;
  padding: 0.35rem 0.75rem;
  border: 1px solid currentColor;
  border-radius: var(--radius-sm);
  background: transparent;
  color: inherit;
  font-size: 0.8rem;
  font-weight: 700;
}
</style>
