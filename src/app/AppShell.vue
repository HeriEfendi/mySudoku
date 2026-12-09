<script setup lang="ts">
import DesktopWindowControls from '../shared/window/DesktopWindowControls.vue'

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

      <div class="shell-right">
        <nav class="shell-nav" aria-label="Navigasi utama">
          <RouterLink to="/" class="nav-link" active-class="is-active">Beranda</RouterLink>
          <RouterLink to="/classic" class="nav-link" active-class="is-active">Classic</RouterLink>
          <RouterLink to="/daily" class="nav-link" active-class="is-active">Daily</RouterLink>
          <RouterLink to="/timed" class="nav-link" active-class="is-active">Waktu</RouterLink>
          <RouterLink to="/killer" class="nav-link" active-class="is-active">Killer</RouterLink>
          <RouterLink to="/collections" class="nav-link" active-class="is-active">Koleksi</RouterLink>
          <RouterLink to="/cities" class="nav-link" active-class="is-active">Kota</RouterLink>
          <RouterLink to="/tournament" class="nav-link" active-class="is-active">Turnamen</RouterLink>
          <RouterLink to="/stats" class="nav-link" active-class="is-active">Statistik</RouterLink>
          <RouterLink to="/settings" class="nav-link" active-class="is-active">Pengaturan</RouterLink>
        </nav>

        <div class="shell-actions">
          <span class="offline-badge"><span aria-hidden="true"></span> Lokal</span>
          <DesktopWindowControls />
        </div>
      </div>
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

.shell-brand,
.shell-right,
.shell-actions,
.shell-nav {
  display: flex;
  align-items: center;
  gap: 0.35rem;
}

.shell-right {
  flex: 1;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.7rem 1rem;
}

.shell-actions {
  flex-wrap: wrap;
  justify-content: flex-end;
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

.nav-link {
  display: inline-flex;
  min-height: 2.25rem;
  align-items: center;
  padding: 0.35rem 0.65rem;
  border: 1px solid transparent;
  border-radius: 999px;
  background: transparent;
  color: var(--color-ink);
  font-size: 0.8rem;
  font-weight: 650;
  text-decoration: none;
  white-space: nowrap;
  transition: background 150ms ease, color 150ms ease;
}

.nav-link:hover {
  background: var(--color-surface-muted);
}

.nav-link.is-active {
  border-color: transparent;
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.offline-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.35rem 0.6rem;
  border: 1px solid var(--color-line);
  border-radius: 99px;
  color: var(--color-ink-muted);
  font-size: 0.76rem;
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

  .shell-right {
    width: 100%;
    flex-wrap: nowrap;
    flex-direction: column-reverse;
    align-items: stretch;
    gap: 0.55rem;
  }

  .shell-nav {
    width: calc(100% + 0.75rem);
    margin-right: -0.75rem;
    overflow-x: auto;
    overscroll-behavior-inline: contain;
    scrollbar-width: none;
    padding: 0.1rem 0.75rem 0.3rem 0;
    -webkit-overflow-scrolling: touch;
  }

  .shell-nav::-webkit-scrollbar { display: none; }

  .shell-actions {
    justify-content: flex-end;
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

  .shell-nav {
    gap: 0.15rem;
  }

  .nav-link {
    min-height: 2.15rem;
    padding: 0.3rem 0.55rem;
    font-size: 0.76rem;
  }
}
</style>
