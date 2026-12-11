<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'

const route = useRoute()
const isHome = computed(() => route.path === '/')

withDefaults(
  defineProps<{
    subtitle?: string
    footerNote?: string
    focusMode?: boolean
  }>(),
  {
    subtitle: 'Sudoku offline-first',
    footerNote: 'Semua data permainan tersimpan lokal',
    focusMode: false,
  },
)
</script>

<template>
  <div class="app-shell">
    <header v-if="!focusMode" class="shell-header">
      <div class="shell-brand">
        <div class="brand-mark" aria-hidden="true">9</div>
        <div>
          <p class="eyebrow">MY SUDOKU</p>
          <h1>{{ subtitle }}</h1>
        </div>
      </div>

      <RouterLink
        :to="isHome ? '/settings' : '/'"
        class="settings-link"
        active-class="is-active"
      >
        {{ isHome ? 'Pengaturan' : 'Home' }}
      </RouterLink>
    </header>

    <main class="shell-content">
      <slot />
    </main>

    <footer v-if="!focusMode" class="shell-footer">
      <span>{{ footerNote }}</span>
      <span>Offline-first · tanpa akun</span>
    </footer>
  </div>
</template>

<style scoped>
.app-shell {
  width: min(100%, 82rem);
  margin: 0 auto;
  padding: clamp(0.75rem, 2.5vw, 1.75rem);
}

.shell-header,
.shell-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.shell-header {
  flex-wrap: wrap;
  gap: 0.9rem 1.5rem;
  margin-bottom: clamp(1rem, 2.8vw, 1.75rem);
  padding-bottom: 0.95rem;
  border-bottom: 1px solid var(--color-line);
}

.shell-brand {
  display: flex;
  align-items: center;
  gap: 0.35rem;
}

.brand-mark {
  display: grid;
  width: 2.6rem;
  aspect-ratio: 1;
  place-items: center;
  border-radius: 0.9rem;
  background: var(--color-accent);
  color: var(--color-accent-ink);
  font-size: 1.45rem;
  font-weight: 800;
}

.shell-header h1 {
  margin: 0;
  color: var(--color-ink);
  font-size: 1.05rem;
}

.eyebrow {
  margin: 0 0 0.2rem;
  color: var(--color-ink-muted);
  font-size: 0.66rem;
  font-weight: 750;
  letter-spacing: 0.12em;
}

.settings-link {
  display: inline-flex;
  min-height: 2.25rem;
  align-items: center;
  padding: 0.35rem 0.65rem;
  border: 1px solid transparent;
  border-radius: 999px;
  background: var(--color-surface-muted);
  color: var(--color-ink);
  font-size: 0.8rem;
  font-weight: 650;
  text-decoration: none;
  white-space: nowrap;
  transition: background 150ms ease, color 150ms ease;
}

.settings-link:hover,
.settings-link.is-active {
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.shell-footer {
  flex-wrap: wrap;
  gap: 0.6rem 1rem;
  margin-top: 1.8rem;
  padding-top: 0.9rem;
  border-top: 1px solid var(--color-line);
  color: var(--color-ink-muted);
  font-size: 0.72rem;
}

@media (max-width: 760px) {
  .shell-header {
    gap: 0.75rem;
  }

  .shell-footer {
    font-size: 0.68rem;
  }
}

@media (max-width: 400px) {
  .app-shell {
    padding: 0.7rem;
  }

  .brand-mark {
    width: 2.35rem;
    border-radius: 0.75rem;
  }

  .shell-header h1 {
    font-size: 0.98rem;
  }

  .settings-link {
    min-height: 2.15rem;
    padding: 0.3rem 0.55rem;
    font-size: 0.76rem;
  }
}
</style>
