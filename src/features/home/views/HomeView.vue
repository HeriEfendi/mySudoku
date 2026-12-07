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
  { to: '/daily', title: 'Daily Challenge', tag: 'Harian', desc: 'Satu puzzle harian deterministik & arsip tanggal.' },
  { to: '/timed', title: 'Tantangan Waktu', tag: 'Timer', desc: 'Hitung mundur 5, 10, atau 15 menit.' },
  { to: '/killer', title: 'Killer Sudoku', tag: 'Kandang', desc: 'Papan 9×9 dengan kandang target jumlah.' },
  { to: '/collections', title: 'Koleksi Kartu', tag: 'Set', desc: 'Sepuluh puzzle bertema dan hadiah ilustrasi orisinal.' },
  { to: '/cities', title: 'Petualangan Kota', tag: '50×50', desc: '50 kota × 50 level dengan keping ilustrasi dan achievement.' },
  { to: '/tournament', title: 'Turnamen Lokal', tag: '3 Ronde', desc: 'Tiga ronde Classic berurutan dengan skor dan medali lokal.' },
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
              <div>
                <strong>{{ mode.title }}</strong>
                <p>{{ mode.desc }}</p>
              </div>
              <span class="stage-tag">{{ mode.tag }}</span>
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
.mode-list {
  display: grid;
  gap: 0.65rem;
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
  padding: 0.65rem 0.8rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-canvas);
  color: var(--color-ink);
  text-decoration: none;
}

.mode-link-card:hover {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
}

.mode-list p {
  margin: 0.15rem 0 0;
  color: var(--color-ink-muted);
  font-size: 0.8rem;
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
