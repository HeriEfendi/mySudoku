<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { formatDuration } from '../../../shared/timer/formatDuration'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import type { GameModeStatDto } from '../../stats/api/GameModeStatDto'
import { classicDifficultyLabel } from '../../classic/api/classicGenerator'
import {
  deleteActiveGame,
  loadActiveGame,
  loadClassicStats,
} from '../../classic/api/gameStorage'

const router = useRouter()
const activeClassic = ref<ActiveGameSnapshot | null>(null)
const stats = ref<GameModeStatDto[]>([])
const errorMessage = ref('')
const needsStorageReset = ref(false)

const filledCount = computed(() => {
  if (!activeClassic.value) return 0
  return activeClassic.value.entries.filter((value) => value !== 0).length
})

const totalCompleted = computed(() =>
  stats.value.filter((item) => item.mode === 'classic').reduce((sum, item) => sum + item.completedCount, 0),
)

const modeShortcuts = [
  { to: '/daily', title: 'Daily Challenge', tag: 'Harian', icon: 'daily', desc: 'Puzzle baru setiap hari, plus arsip tanggal.' },
  { to: '/timed', title: 'Tantangan Waktu', tag: '5–15 menit', icon: 'timed', desc: 'Uji fokusmu sebelum waktu habis.' },
  { to: '/killer', title: 'Killer Sudoku', tag: 'Strategi', icon: 'killer', desc: 'Pecahkan kandang dan jumlahnya.' },
  { to: '/collections', title: 'Koleksi Kartu', tag: 'Koleksi', icon: 'collections', desc: 'Selesaikan set dan buka ilustrasi.' },
  { to: '/cities', title: 'Petualangan Kota', tag: '50 kota', icon: 'cities', desc: 'Jelajahi kota lewat puzzle dan cerita.' },
  { to: '/tournament', title: 'Turnamen Lokal', tag: '3 ronde', icon: 'tournament', desc: 'Rangkai kemenangan dan raih medali.' },
] as const

async function refreshHome() {
  if (!isTauri()) return
  errorMessage.value = ''
  needsStorageReset.value = false
  try {
    const [saved, loadedStats] = await Promise.all([loadActiveGame('classic'), loadClassicStats()])
    activeClassic.value = saved
    stats.value = loadedStats.filter((item) => item.mode === 'classic')
  } catch (error) {
    const appError = toAppIpcError(error, 'Data permainan lokal gagal dimuat.')
    errorMessage.value = appError.message
    needsStorageReset.value =
      appError.code === 'STORAGE_CORRUPT_DATA' ||
      appError.code === 'STORAGE_UNSUPPORTED_SCHEMA'
  }
}

async function resetCorruptClassic() {
  try {
    await deleteActiveGame('classic')
    activeClassic.value = null
    needsStorageReset.value = false
    errorMessage.value = ''
  } catch (error) {
    errorMessage.value = toAppIpcError(error, 'Data permainan lokal gagal dihapus.').message
  }
}

function resumeClassic() {
  void router.push('/classic')
}

function openClassicSetup() {
  void router.push({ path: '/classic', query: { setup: '1' } })
}

onMounted(() => {
  void refreshHome()
})
</script>

<template>
  <div class="home-page">
    <StatusBanner
      v-if="errorMessage"
      kind="error"
      :message="errorMessage"
      :action-label="needsStorageReset ? 'Hapus data rusak' : undefined"
      @action="resetCorruptClassic"
    />

    <section class="hero-card" aria-label="Permainan Classic">
      <div class="hero-copy">
        <p class="eyebrow">RUANG SUDOKU PRIBADIMU</p>
        <h2>Rileks sejenak.<br />Asah pikiran.</h2>
        <p class="hero-description">Pilih puzzle, temukan ritmemu, dan nikmati setiap langkah.</p>
        <div class="hero-actions">
          <button type="button" class="primary-button" @click="openClassicSetup">
            Mulai bermain Classic
          </button>
        </div>
        <div class="hero-meta">
          <span aria-hidden="true">●</span> Offline, tanpa akun, progres tersimpan
        </div>
      </div>

      <div class="hero-art" aria-hidden="true">
        <div class="mini-board">
          <span
            v-for="cell in 36"
            :key="cell"
            :class="{
              filled: [1, 4, 8, 11, 15, 18, 22, 25, 29, 32, 36].includes(cell),
              highlighted: [15, 16, 21].includes(cell),
            }"
          >
            {{ [1, 4, 8, 11, 15, 18, 22, 25, 29, 32, 36].includes(cell) ? ((cell * 7) % 9) + 1 : '' }}
          </span>
        </div>
        <span class="art-spark spark-one">✦</span>
        <span class="art-spark spark-two">✧</span>
      </div>

      <div v-if="activeClassic && !activeClassic.completed" class="resume-box">
        <div>
          <span class="resume-tag">Permainan aktif</span>
          <h3>Classic · {{ classicDifficultyLabel(activeClassic.difficulty) }}</h3>
          <p>
            {{ filledCount }}/81 sel terisi · Waktu
            <strong>{{ formatDuration(activeClassic.elapsedSeconds) }}</strong> · Petunjuk
            {{ activeClassic.hintsUsed }}
          </p>
        </div>
        <button type="button" class="primary-button" @click="resumeClassic">
          Lanjutkan permainan
        </button>
      </div>
    </section>

    <section class="grid-two">
      <div class="panel-card mode-panel" aria-label="Mode permainan lainnya">
        <div class="section-head">
          <div>
            <h3>Mode Permainan</h3>
            <p>Pilih mode sesuai suasana bermainmu.</p>
          </div>
        </div>
        <ul class="mode-list">
          <li v-for="mode in modeShortcuts" :key="mode.to">
            <RouterLink class="mode-link-card" :to="mode.to">
              <span class="mode-icon" aria-hidden="true">
                <svg v-if="mode.icon === 'daily'" viewBox="0 0 24 24">
                  <rect x="3.5" y="5" width="17" height="15.5" rx="2.5" />
                  <path d="M8 3.5v3M16 3.5v3M3.5 9.5h17M12 12.5l1.1 2.2 2.4.3-1.7 1.7.4 2.4-2.2-1.1-2.2 1.1.4-2.4-1.7-1.7 2.4-.3z" />
                </svg>
                <svg v-else-if="mode.icon === 'timed'" viewBox="0 0 24 24">
                  <circle cx="12" cy="13" r="8" />
                  <path d="M9.5 3.5h5M12 13V9.5M12 13l2.5 1.5" />
                </svg>
                <svg v-else-if="mode.icon === 'killer'" viewBox="0 0 24 24">
                  <path d="M17.5 6H7.5l5 6-5 6h10" />
                </svg>
                <svg v-else-if="mode.icon === 'collections'" viewBox="0 0 24 24">
                  <rect x="4" y="6" width="13" height="14" rx="2" />
                  <path d="M8 4h10a2 2 0 0 1 2 2v11" />
                  <path d="M8 11h5M8 14.5h5" />
                </svg>
                <svg v-else-if="mode.icon === 'cities'" viewBox="0 0 24 24">
                  <path d="M12 20.5s6-5.3 6-10.5a6 6 0 1 0-12 0c0 5.2 6 10.5 6 10.5z" />
                  <circle cx="12" cy="10" r="2.2" />
                </svg>
                <svg v-else viewBox="0 0 24 24">
                  <path d="M8 5h8v5a4 4 0 0 1-8 0zM8 7H5.5a1.5 1.5 0 0 0 0 3H8M16 7h2.5a1.5 1.5 0 0 1 0 3H16M12 14v4M8.5 19.5h7" />
                </svg>
              </span>
              <div class="mode-body">
                <strong>{{ mode.title }}</strong>
                <p>{{ mode.desc }}</p>
              </div>
              <span class="mode-trailing">
                <span class="stage-tag">{{ mode.tag }}</span>
                <span class="mode-arrow" aria-hidden="true">↗</span>
              </span>
            </RouterLink>
          </li>
        </ul>
      </div>

      <div class="panel-card stats-panel" aria-label="Statistik Classic lokal">
        <div class="section-head">
          <div>
            <h3>Statistik Lokal</h3>
            <p>Total selesai: <strong>{{ totalCompleted }}</strong> puzzle Classic</p>
          </div>
          <div class="panel-links">
            <RouterLink class="inline-link" to="/stats">Semua statistik</RouterLink>
            <RouterLink class="inline-link" to="/settings">Pengaturan</RouterLink>
          </div>
        </div>

        <ul v-if="stats.length > 0" class="stats-list">
          <li v-for="item in stats" :key="item.difficulty">
            <span>{{ classicDifficultyLabel(item.difficulty) }}</span>
            <strong>
              {{ item.completedCount }}× · Terbaik
              {{ item.bestTimeSeconds !== null ? formatDuration(item.bestTimeSeconds) : '—' }}
            </strong>
          </li>
        </ul>
        <p v-else class="empty-note">
          Belum ada puzzle Classic yang selesai. Selesaikan satu puzzle untuk mencatat rekor lokal.
        </p>
      </div>
    </section>

  </div>
</template>

<style scoped>
.home-page {
  display: grid;
  gap: clamp(1rem, 2vw, 1.5rem);
}

.start-card,
.panel-card {
  border: 1px solid var(--color-line);
  border-radius: 1.35rem;
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.hero-card {
  position: relative;
  min-height: 16.5rem;
  display: grid;
  grid-template-columns: minmax(0, 1.35fr) minmax(13rem, 0.65fr);
  align-items: center;
  gap: 1.25rem;
  overflow: hidden;
  padding: clamp(1.4rem, 4vw, 2.35rem);
  border: 1px solid rgb(255 255 255 / 12%);
  border-radius: var(--radius-lg);
  background: linear-gradient(145deg, #165f5a 0%, #0f3f45 60%, #132c33 100%);
  color: #f3faf8;
  box-shadow: var(--shadow-card);
}

.eyebrow {
  margin: 0 0 0.55rem;
  color: rgb(220 239 235 / 78%);
  font-size: 0.7rem;
  font-weight: 800;
  letter-spacing: 0.14em;
}

.hero-copy h2 {
  margin: 0 0 0.6rem;
  color: #ffffff;
  font-size: clamp(1.95rem, 4.6vw, 2.95rem);
  font-weight: 760;
  letter-spacing: -0.045em;
  line-height: 1.04;
}

.hero-description {
  margin: 0;
  max-width: 34ch;
  color: rgb(237 244 242 / 86%);
  font-size: clamp(0.95rem, 1.4vw, 1.05rem);
  line-height: 1.55;
}

.hero-actions {
  margin-top: 1.2rem;
}

.hero-actions .primary-button {
  background: #84d0c0;
  color: #0d2624;
  font-weight: 750;
}

.hero-meta {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  margin-top: 0.9rem;
  color: rgb(220 239 235 / 76%);
  font-size: 0.78rem;
}

.hero-meta span {
  color: #84d0c0;
  font-size: 0.55rem;
}

.hero-art {
  position: relative;
  display: grid;
  min-height: 11rem;
  place-items: center;
}

.mini-board {
  display: grid;
  width: min(100%, 13rem);
  aspect-ratio: 1;
  grid-template-columns: repeat(6, 1fr);
  overflow: hidden;
  transform: rotate(5deg);
  border: 4px solid rgb(255 255 255 / 22%);
  border-radius: 1rem;
  background: rgb(255 255 255 / 12%);
  box-shadow: 0 1.1rem 2.6rem rgb(0 0 0 / 28%);
}

.mini-board span {
  display: grid;
  place-items: center;
  border-right: 1px solid rgb(255 255 255 / 16%);
  border-bottom: 1px solid rgb(255 255 255 / 16%);
  color: rgb(237 244 242 / 65%);
  font-size: clamp(0.75rem, 2vw, 1rem);
}

.mini-board span:nth-child(3n) { border-right: 2px solid rgb(132 208 192 / 65%); }
.mini-board span:nth-child(n + 19) { border-bottom: 0; }
.mini-board .filled { color: #ffffff; font-weight: 750; }
.mini-board .highlighted { background: rgb(132 208 192 / 28%); color: #fde68a; }

.art-spark {
  position: absolute;
  color: #fde68a;
  font-size: 1.65rem;
}

.spark-one { top: 0.8rem; right: 0.8rem; }
.spark-two { bottom: 0.4rem; left: 0.4rem; font-size: 1.3rem; }

.start-card,
.panel-card {
  padding: clamp(1rem, 2.4vw, 1.5rem);
}

.resume-box {
  grid-column: 1 / -1;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.85rem;
  padding: 0.95rem 1.1rem;
  border: 1px solid rgb(255 255 255 / 24%);
  border-radius: var(--radius-md);
  background: rgb(255 255 255 / 12%);
}

.resume-box .primary-button {
  background: #ffffff;
  color: #0f3f45;
}

.resume-tag {
  display: inline-block;
  margin-bottom: 0.2rem;
  color: #fde68a;
  font-size: 0.72rem;
  font-weight: 750;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}

.resume-box h3,
.start-card h3,
.panel-card h3 {
  margin: 0 0 0.25rem;
  letter-spacing: -0.025em;
}

.resume-box h3 {
  color: #ffffff;
}

.resume-box p {
  margin: 0;
  color: rgb(237 244 242 / 86%);
  font-size: 0.88rem;
}

.resume-box p,
.section-head p,
.empty-note {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.88rem;
}

.section-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  margin-bottom: 1rem;
}

.section-kicker {
  margin: 0 0 0.2rem !important;
  color: var(--color-accent) !important;
  font-size: 0.68rem !important;
  font-weight: 800;
  letter-spacing: 0.12em;
}

.primary-button {
  min-height: 2.9rem;
  padding: 0.65rem 1.1rem;
  border: 0;
  border-radius: 0.85rem;
  background: var(--color-accent);
  color: var(--color-accent-ink);
  font-weight: 700;
  transition: transform 160ms ease, filter 160ms ease;
}

.primary-button:hover { transform: translateY(-1px); filter: brightness(1.06); }
.primary-button:active { transform: translateY(0); }

.start-card > .section-head > div > p:last-child {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.88rem;
}

.grid-two {
  display: grid;
  grid-template-columns: minmax(0, 1.35fr) minmax(0, 0.85fr);
  gap: clamp(0.85rem, 1.8vw, 1.25rem);
  align-items: start;
}

.mode-list {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.65rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.stats-list {
  display: grid;
  gap: 0.55rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.stats-list li,
.mode-link-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.75rem 0.85rem;
  border: 1px solid var(--color-line);
  border-radius: 0.9rem;
  background: var(--color-surface);
  color: var(--color-ink);
  text-decoration: none;
}

.mode-link-card:hover {
  border-color: color-mix(in srgb, var(--color-accent) 60%, var(--color-line));
  background: var(--color-accent-soft);
  transform: translateY(-1px);
}

.mode-link-card {
  min-height: 5rem;
  justify-content: flex-start;
  transition: transform 150ms ease, border-color 150ms ease, background 150ms ease;
}

.mode-icon {
  display: grid;
  width: 2.65rem;
  height: 2.65rem;
  flex: 0 0 2.65rem;
  place-items: center;
  border-radius: 0.85rem;
  background: var(--color-accent-soft);
  color: var(--color-accent);
  transition: background-color 150ms ease;
}

.mode-icon svg {
  width: 1.25rem;
  height: 1.25rem;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.mode-link-card:hover .mode-icon {
  background: color-mix(in srgb, var(--color-accent) 22%, transparent);
}

.mode-link-card > div { min-width: 0; }
.mode-link-card strong { font-size: 0.92rem; }

.mode-trailing {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
  gap: 0.55rem;
  margin-left: auto;
}

.mode-arrow {
  color: var(--color-ink-muted);
  font-size: 0.9rem;
}

.mode-list p {
  margin: 0.15rem 0 0;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
  line-height: 1.4;
}

.panel-links {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
}

.stage-tag {
  flex: 0 0 auto;
  padding: 0.2rem 0.55rem;
  border-radius: 99px;
  background: var(--color-canvas);
  color: var(--color-ink-muted);
  font-size: 0.72rem;
  font-weight: 700;
}

.inline-link {
  color: var(--color-accent);
  font-size: 0.88rem;
  font-weight: 700;
  text-decoration: none;
}

@media (max-width: 900px) {
  .grid-two {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 760px) {
  .hero-card {
    grid-template-columns: minmax(0, 1fr) minmax(8rem, 0.55fr);
    min-height: 13rem;
  }

  .mode-list { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .mode-link-card { align-items: flex-start; padding-right: 0.65rem; }
  .mode-trailing .stage-tag { display: none; }
}

@media (max-width: 480px) {
  .hero-card {
    grid-template-columns: minmax(0, 1fr);
    padding: 1.25rem;
  }

  .hero-copy h2 { font-size: clamp(2rem, 10vw, 2.65rem); }
  .hero-art { position: absolute; right: -1.6rem; bottom: -3.6rem; width: 9.5rem; min-height: 0; opacity: 0.24; }
  .mini-board { width: 9.5rem; }
  .art-spark { display: none; }
  .hero-copy { position: relative; z-index: 1; max-width: 23rem; }
  .hero-meta { max-width: 15rem; font-size: 0.72rem; }
  .resume-box { align-items: stretch; }
  .resume-box .primary-button { width: 100%; }
  .section-head { align-items: flex-start; }
  .section-head > .primary-button { width: 100%; }
  .mode-list { grid-template-columns: minmax(0, 1fr); }
  .mode-trailing .stage-tag { display: inline-flex; }
}
</style>
