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

const upcomingModes = [
  { title: 'Daily Challenge', stage: 'Tahap 2', desc: 'Satu puzzle harian deterministik & arsip tanggal.' },
  { title: 'Tantangan Waktu', stage: 'Tahap 2', desc: 'Hitung mundur 5, 10, atau 15 menit.' },
  { title: 'Killer Sudoku', stage: 'Tahap 3', desc: 'Papan 9×9 dengan kandang target jumlah.' },
  { title: 'Koleksi, Petualangan Kota & Turnamen', stage: 'Tahap 4', desc: 'Kartu puzzle, 50 kota × 50 level, dan tiga ronde turnamen lokal.' },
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
        <p class="eyebrow">BERANDA · OFFLINE</p>
        <h2>Bermain Sudoku langsung, tanpa akun.</h2>
        <p>
          Semua puzzle Classic dibuat langsung di perangkat dengan verifikasi solusi unik dan
          penyimpanan otomatis.
        </p>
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
          <h3>Mulai Classic Baru</h3>
          <p>Enam tingkat kesulitan berbasis solver logika.</p>
        </div>
        <button type="button" class="primary-button" @click="startClassicFlow">
          Main Classic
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
          <RouterLink class="inline-link" to="/settings">Pengaturan</RouterLink>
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
        <h3>Mode Mendatang</h3>
        <ul class="upcoming-list">
          <li v-for="mode in upcomingModes" :key="mode.title">
            <div>
              <strong>{{ mode.title }}</strong>
              <p>{{ mode.desc }}</p>
            </div>
            <span class="stage-tag">{{ mode.stage }}</span>
          </li>
        </ul>
        <RouterLink class="primary-button" to="/daily">Buka Daily Challenge</RouterLink>
        <RouterLink class="secondary-button" to="/timed">Tantangan Waktu</RouterLink>
        <RouterLink class="secondary-button" to="/killer">Main Killer Sudoku</RouterLink>
        <RouterLink class="secondary-button" to="/collections">Buka Koleksi Kartu</RouterLink>
        <RouterLink class="secondary-button" to="/cities">Petualangan Kota</RouterLink>
        <RouterLink class="secondary-button" to="/tournament">Turnamen Lokal</RouterLink>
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
  gap: 1.15rem;
}

.hero-card,
.start-card,
.panel-card {
  padding: clamp(1rem, 3vw, 1.45rem);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.hero-card {
  display: grid;
  gap: 1rem;
}

.eyebrow {
  margin: 0 0 0.25rem;
  color: var(--color-ink-muted);
  font-size: 0.7rem;
  font-weight: 750;
  letter-spacing: 0.1em;
}

.hero-copy h2 {
  margin: 0 0 0.45rem;
  font-size: clamp(1.35rem, 3.2vw, 1.95rem);
}

.hero-copy p:last-child {
  margin: 0;
  color: var(--color-ink-muted);
  line-height: 1.55;
}

.resume-box {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.85rem;
  padding: 0.9rem 1rem;
  border: 1px solid var(--color-accent);
  border-radius: var(--radius-md);
  background: var(--color-accent-soft);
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
  margin: 0 0 0.25rem;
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
  margin-bottom: 0.9rem;
}

.primary-button {
  min-height: 2.8rem;
  padding: 0.55rem 1.15rem;
  border: 0;
  border-radius: var(--radius-sm);
  background: var(--color-accent);
  color: var(--color-accent-ink);
  font-weight: 700;
}

.grid-two {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1.15rem;
}

.stats-list,
.upcoming-list {
  display: grid;
  gap: 0.65rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.stats-list li,
.upcoming-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.6rem 0.75rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-canvas);
}

.upcoming-list p {
  margin: 0.15rem 0 0;
  color: var(--color-ink-muted);
  font-size: 0.8rem;
}

.stage-tag {
  flex: 0 0 auto;
  padding: 0.2rem 0.55rem;
  border-radius: 99px;
  background: var(--color-surface-muted);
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
  .grid-two {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
