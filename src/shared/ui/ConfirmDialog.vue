<script setup lang="ts">
import { ref, useId, watch } from 'vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    title: string
    message: string
    icon?: string
    confirmLabel?: string
    cancelLabel?: string
    danger?: boolean
  }>(),
  {
    confirmLabel: 'Lanjutkan',
    cancelLabel: 'Batal',
    danger: false,
  },
)

const emit = defineEmits<{
  confirm: []
  cancel: []
}>()

const dialogRef = ref<HTMLDialogElement | null>(null)
const titleId = useId()
const descId = useId()

watch(
  () => props.open,
  (isOpen) => {
    const el = dialogRef.value
    if (!el) return
    if (isOpen && !el.open) {
      if (typeof el.showModal === 'function') {
        el.showModal()
      } else {
        el.setAttribute('open', '')
      }
    } else if (!isOpen && el.open) {
      if (typeof el.close === 'function') {
        el.close()
      } else {
        el.removeAttribute('open')
      }
    }
  },
  { flush: 'post', immediate: true },
)

function handleClose() {
  const el = dialogRef.value
  const choice = el?.returnValue ?? ''
  if (el) {
    el.returnValue = ''
  }
  if (choice === 'confirm') {
    emit('confirm')
  } else {
    emit('cancel')
  }
}

function handleCancel(event: Event) {
  event.preventDefault()
  emit('cancel')
}
</script>

<template>
  <dialog
    ref="dialogRef"
    class="confirm-dialog"
    :aria-labelledby="titleId"
    :aria-describedby="descId"
    @cancel="handleCancel"
    @close="handleClose"
  >
    <h1 :id="titleId" class="dialog-title">{{ title }}</h1>
    <span v-if="icon" class="dialog-icon" aria-hidden="true">{{ icon }}</span>
    <p :id="descId" class="dialog-message">{{ message }}</p>
    <form method="dialog" class="dialog-actions">
      <button type="submit" value="cancel" class="btn-secondary" autofocus>
        {{ cancelLabel }}
      </button>
      <button
        type="submit"
        value="confirm"
        class="btn-primary"
        :class="{ 'is-danger': danger }"
      >
        {{ confirmLabel }}
      </button>
    </form>
  </dialog>
</template>

<style scoped>
.confirm-dialog {
  width: min(92vw, 26rem);
  padding: 1.35rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  color: var(--color-ink);
  box-shadow: var(--shadow-card);
}

.dialog-title {
  margin: 0 0 0.5rem;
  font-size: 1.1rem;
  font-weight: 750;
}

.dialog-icon { display: block; margin: 0 0 .45rem; font-size: 2rem; }

.dialog-message {
  margin: 0 0 1.2rem;
  color: var(--color-ink-muted);
  font-size: 0.92rem;
  line-height: 1.5;
}

.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.65rem;
}

.btn-secondary,
.btn-primary {
  min-height: 2.65rem;
  padding: 0.5rem 1rem;
  border-radius: var(--radius-sm);
  font-weight: 700;
}

.btn-secondary {
  border: 1px solid var(--color-line);
  background: var(--color-surface);
  color: var(--color-ink);
}

.btn-primary {
  border: 0;
  background: var(--color-accent);
  color: var(--color-accent-ink);
}

.btn-primary.is-danger {
  background: var(--color-danger);
  color: #ffffff;
}
</style>
