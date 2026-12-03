<script setup lang="ts">
import DesktopWindowControls from '../shared/window/DesktopWindowControls.vue'

withDefaults(
  defineProps<{
    subtitle?: string
    footerNote?: string
  }>(),
  {
    subtitle: 'Sudoku offline-first',
    footerNote: 'Semua data permainan tersimpan lokal',
  },
)
</script>

<template>
  <div class="app-shell">
    <header class="shell-header">
      <div class="shell-brand">
        <div class="brand-mark" aria-hidden="true">9</div>
        <div>
          <p class="eyebrow">MY SUDOKU</p>
          <h1>{{ subtitle }}</h1>
        </div>
      </div>
      <div class="shell-actions">
        <span class="offline-badge"><span aria-hidden="true"></span> Lokal</span>
        <DesktopWindowControls />
      </div>
    </header>

    <main class="shell-content">
      <slot />
    </main>

    <footer class="shell-footer">
      <span>{{ footerNote }}</span>
      <span>Offline-first · tanpa akun</span>
    </footer>
  </div>
</template>

<style scoped>
.app-shell {
  width: min(100%, 76rem);
  margin: 0 auto;
  padding: clamp(1.1rem, 4vw, 2.5rem);
}

.shell-header,
.shell-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.shell-header {
  gap: 0.9rem;
  margin-bottom: clamp(2rem, 6vw, 3.5rem);
}

.shell-brand,
.shell-actions {
  display: flex;
  align-items: center;
  gap: 0.8rem;
}

.shell-actions {
  justify-content: flex-end;
  flex-wrap: wrap;
}

.brand-mark {
  display: grid;
  width: 2.8rem;
  aspect-ratio: 1;
  place-items: center;
  border-radius: 0.85rem;
  background: var(--color-accent);
  color: #ffffff;
  font-size: 1.55rem;
  font-weight: 800;
}

.shell-header h1 {
  margin: 0;
  color: var(--color-ink);
  font-size: 1.1rem;
}

.eyebrow {
  margin: 0 0 0.25rem;
  color: var(--color-ink-muted);
  font-size: 0.68rem;
  font-weight: 750;
  letter-spacing: 0.12em;
}

.offline-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.42rem 0.7rem;
  border: 1px solid var(--color-line);
  border-radius: 99px;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
}

.offline-badge span {
  width: 0.45rem;
  aspect-ratio: 1;
  border-radius: 50%;
  background: var(--color-accent);
}

.shell-footer {
  flex-wrap: wrap;
  gap: 0.6rem 1rem;
  margin-top: 1.35rem;
  color: var(--color-ink-muted);
  font-size: 0.72rem;
}

@media (max-width: 760px) {
  .shell-header {
    align-items: flex-start;
  }

  .shell-actions {
    align-items: flex-end;
    flex-direction: column;
  }
}

@media (max-width: 400px) {
  .app-shell {
    padding: 0.85rem;
  }
}
</style>
