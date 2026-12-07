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
  padding: clamp(0.85rem, 3.2vw, 2rem);
}

.shell-header,
.shell-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.shell-header {
  flex-wrap: wrap;
  gap: 0.85rem;
  margin-bottom: clamp(1.1rem, 3.5vw, 2rem);
}

.shell-brand,
.shell-right,
.shell-actions,
.shell-nav {
  display: flex;
  align-items: center;
  gap: 0.65rem;
}

.shell-right {
  flex-wrap: wrap;
  justify-content: flex-end;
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
  border-radius: 0.8rem;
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
  min-height: 2.35rem;
  align-items: center;
  padding: 0.35rem 0.7rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-surface);
  color: var(--color-ink);
  font-size: 0.84rem;
  font-weight: 650;
  text-decoration: none;
}

.nav-link.is-active {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.offline-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.38rem 0.65rem;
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
  margin-top: 1.35rem;
  color: var(--color-ink-muted);
  font-size: 0.72rem;
}

@media (max-width: 760px) {
  .shell-header {
    align-items: flex-start;
  }

  .shell-right {
    width: 100%;
    justify-content: space-between;
  }
}

@media (max-width: 400px) {
  .app-shell {
    padding: 0.65rem;
  }

  .nav-link {
    padding: 0.3rem 0.55rem;
    font-size: 0.78rem;
  }
}
</style>
