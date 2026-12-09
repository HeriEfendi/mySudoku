<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { formatDuration } from '../../../shared/timer/formatDuration'
import ConfirmDialog from '../../../shared/ui/ConfirmDialog.vue'
import DifficultyPicker from '../../../shared/ui/DifficultyPicker.vue'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import type { GameModeStatDto } from '../../stats/api/GameModeStatDto'
import {
  CLASSIC_DIFFICULTY_OPTIONS,
  classicDifficultyLabel,
  type ClassicDifficulty,
} from '../../classic/api/classicGenerator'
import {
  deleteActiveGame,
  loadActiveGame,
  loadClassicStats,
} from '../../classic/api/gameStorage'

const router = useRouter()
const activeClassic = ref<ActiveGameSnapshot | null>(null)
const stats = ref<GameModeStatDto[]>([])
const selectedDifficulty = ref<ClassicDifficulty>('easy')
const errorMessage = ref('')
const needsStorageReset = ref(false)
const showReplaceConfirm = ref(false)

const filledCount = computed(() => {
  if (!activeClassic.value) return 0
  return activeClassic.value.entries.filter((value) => value !== 0).length
})

const totalCompleted = computed(() =>
  stats.value.filter((item) => item.mode === 'classic').reduce((sum, item) => sum + item.completedCount, 0),
)

const modeShortcuts = [
  { to: '/daily', title: 'Daily Challenge', tag: 'Harian', icon: '✦', desc: 'Puzzle baru setiap hari, plus arsip tanggal.' },
  { to: '/timed', title: 'Tantangan Waktu', tag: '5–15 menit', icon: '◷', desc: 'Uji fokusmu sebelum waktu habis.' },
  { to: '/killer', title: 'Killer Sudoku', tag: 'Strategi', icon: '∑', desc: 'Pecahkan kandang dan jumlahnya.' },
  { to: '/collections', title: 'Koleksi Kartu', tag: 'Koleksi', icon: '▤', desc: 'Selesaikan set dan buka ilustrasi.' },
  { to: '/cities', title: 'Petualangan Kota', tag: '50 kota', icon: '⌖', desc: 'Jelajahi kota lewat puzzle dan cerita.' },
  { to: '/tournament', title: 'Turnamen Lokal', tag: '3 ronde', icon: '♜', desc: 'Rangkai kemenangan dan raih medali.' },
]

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

function startClassicFlow() {
  if (activeClassic.value && !activeClassic.value.completed) {
    showReplaceConfirm.value = true
    return
  }
  void confirmStartClassic()
}

async function confirmStartClassic() {
  showReplaceConfirm.value = false
  if (isTauri() && activeClassic.value) {
    try {
      await deleteActiveGame('classic')
    } catch (error) {
      errorMessage.value = toAppIpcError(error, 'Gagal menghapus sesi lama.').message
      return
    }
  }
  void router.push({
    path: '/classic',
    query: { difficulty: selectedDifficulty.value, start: '1' },
  })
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

    <section class="start-card" aria-label="Mulai Classic baru">
      <div class="section-head">
        <div>
          <p class="section-kicker">MULAI BERMAIN</p>
          <h3>Pilih tantanganmu</h3>
          <p>Mulai dari Classic, lalu coba mode lainnya kapan saja.</p>
        </div>
        <button type="button" class="primary-button" @click="startClassicFlow">
          Mulai Classic <span aria-hidden="true">→</span>
        </button>
      </div>

      <DifficultyPicker
        v-model="selectedDifficulty"
        :options="CLASSIC_DIFFICULTY_OPTIONS"
        aria-label="Pilih tingkat kesulitan Classic"
      />
    </section>

    <section class="grid-two">
      <div class="panel-card" aria-label="Statistik Classic lokal">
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

      <div class="panel-card" aria-label="Mode permainan lainnya">
        <h3>Mode Permainan</h3>
        <ul class="mode-list">
          <li v-for="mode in modeShortcuts" :key="mode.to">
            <RouterLink class="mode-link-card" :to="mode.to">
              <span class="mode-icon" aria-hidden="true">{{ mode.icon }}</span>
              <div>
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
    </section>

    <ConfirmDialog
      :open="showReplaceConfirm"
      title="Ganti permainan Classic?"
      message="Anda masih memiliki permainan Classic yang belum selesai. Memulai permainan baru akan menggantikan progres sebelumnya."
      confirm-label="Mulai baru"
      cancel-label="Batal"
      :danger="true"
      @confirm="confirmStartClassic"
      @cancel="showReplaceConfirm = false"
    />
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
  min-height: 16rem;
  display: grid;
  grid-template-columns: minmax(0, 1.35fr) minmax(13rem, 0.65fr);
  align-items: center;
  gap: 1rem;
  overflow: hidden;
  padding: clamp(1.35rem, 4vw, 2.5rem);
  border: 1px solid color-mix(in srgb, var(--color-accent) 20%, var(--color-line));
  border-radius: 1.6rem;
  background:
    radial-gradient(ellipse at 82% 20%, color-mix(in srgb, var(--color-accent) 17%, transparent), transparent 38%),
    linear-gradient(120deg, var(--color-surface), var(--color-accent-soft));
  box-shadow: var(--shadow-card);
}

.eyebrow {
  margin: 0 0 0.65rem;
  color: var(--color-accent);
  font-size: 0.7rem;
  font-weight: 800;
  letter-spacing: 0.14em;
}

.hero-copy h2 {
  margin: 0 0 0.6rem;
  font-size: clamp(2rem, 5vw, 3.15rem);
  font-weight: 760;
  letter-spacing: -0.055em;
  line-height: 1.02;
}

.hero-description {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: clamp(0.95rem, 1.4vw, 1.08rem);
  line-height: 1.6;
}

.hero-meta {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  margin-top: 1rem;
  color: var(--color-ink-muted);
  font-size: 0.78rem;
}

.hero-meta span {
  color: var(--color-accent);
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
  border: 5px solid var(--color-surface);
  border-radius: 1rem;
  background: var(--color-surface);
  box-shadow: 0 1.1rem 2.6rem rgb(23 47 54 / 18%);
}

.mini-board span {
  display: grid;
  place-items: center;
  border-right: 1px solid var(--color-line);
  border-bottom: 1px solid var(--color-line);
  color: var(--color-ink-muted);
  font-size: clamp(0.75rem, 2vw, 1rem);
}

.mini-board span:nth-child(3n) { border-right: 2px solid var(--color-accent); }
.mini-board span:nth-child(n + 19) { border-bottom: 0; }
.mini-board .filled { color: var(--color-ink); font-weight: 750; }
.mini-board .highlighted { background: var(--color-accent-soft); color: var(--color-accent); }

.art-spark {
  position: absolute;
  color: var(--color-accent);
  font-size: 1.8rem;
}

.spark-one { top: 0.8rem; right: 0.8rem; }
.spark-two { bottom: 0.4rem; left: 0.4rem; font-size: 1.4rem; }

.start-card,
.panel-card {
  padding: clamp(1rem, 2.4vw, 1.55rem);
}

.resume-box {
  grid-column: 1 / -1;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.85rem;
  padding: 1rem 1.1rem;
  border: 1px solid color-mix(in srgb, var(--color-accent) 35%, var(--color-line));
  border-radius: 1rem;
  background: color-mix(in srgb, var(--color-surface) 75%, var(--color-accent-soft));
}

.resume-tag {
  display: inline-block;
  margin-bottom: 0.2rem;
  color: var(--color-accent);
  font-size: 0.72rem;
  font-weight: 750;
  text-transform: uppercase;
}

.resume-box h3,
.start-card h3,
.panel-card h3 {
  margin: 0 0 0.3rem;
  letter-spacing: -0.025em;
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
  grid-template-columns: minmax(0, 0.85fr) minmax(0, 1.15fr);
  gap: clamp(0.85rem, 1.8vw, 1.25rem);
}

.stats-list,
.mode-list {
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
  flex: 0 0 2.65rem;
  aspect-ratio: 1;
  place-items: center;
  border-radius: 0.85rem;
  background: var(--color-accent-soft);
  color: var(--color-accent);
  font-size: 1.3rem;
  font-weight: 750;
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

@media (max-width: 760px) {
  .hero-card {
    grid-template-columns: minmax(0, 1fr) minmax(8rem, 0.55fr);
    min-height: 13rem;
  }

  .grid-two {
    grid-template-columns: minmax(0, 1fr);
  }

  .mode-list { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .mode-link-card { align-items: flex-start; }
  .mode-link-card { position: relative; padding-right: 0.65rem; }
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
