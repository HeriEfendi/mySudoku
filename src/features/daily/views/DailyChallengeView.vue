<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { formatDuration } from '../../../shared/timer/formatDuration'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { loadDailySummary, localIsoDate, openDailyChallenge } from '../api/dailyChallenge'
import type { DailySummaryDto } from '../api/DailySummaryDto'
import type { DailyArchiveEntryDto } from '../api/DailyArchiveEntryDto'

const router = useRouter()
const today = localIsoDate()
const summary = ref<DailySummaryDto | null>(null)
const error = ref('')
const busyDate = ref('')
const calendar = ref<DailyArchiveEntryDto[]>([])

async function refresh() {
  if (!isTauri()) return
  try {
    summary.value = await loadDailySummary(today)
    const opened = new Map(summary.value.entries.map((entry) => [entry.dateIso, entry]))
    const first = new Date(`${summary.value.firstReleaseDate}T12:00:00`)
    const last = new Date(`${today}T12:00:00`)
    const days: DailyArchiveEntryDto[] = []
    for (const cursor = new Date(first); cursor <= last; cursor.setDate(cursor.getDate() + 1)) {
      const dateIso = localIsoDate(cursor)
      days.push(opened.get(dateIso) ?? { dateIso, difficulty: '', generatorVersion: 0, completed: false, inProgress: false, elapsedSeconds: 0, hintsUsed: 0 })
    }
    calendar.value = days.reverse()
  }
  catch (cause) { error.value = toAppIpcError(cause, 'Arsip Daily gagal dimuat.').message }
}

async function play(date: string) {
  if (!isTauri() || busyDate.value) return
  busyDate.value = date
  error.value = ''
  try {
    await openDailyChallenge(date, today)
    await router.push({ path: '/classic', query: { mode: 'daily' } })
  } catch (cause) { error.value = toAppIpcError(cause, 'Puzzle Daily gagal dibuka.').message }
  finally { busyDate.value = '' }
}

onMounted(refresh)
</script>

<template>
  <main class="daily-page">
    <StatusBanner v-if="error" kind="error" :message="error" />
    <section class="panel-card">
      <p class="eyebrow">TANTANGAN HARIAN · OFFLINE</p>
      <h2>Daily Challenge</h2>
      <p>Satu puzzle Classic deterministik untuk setiap tanggal perangkat.</p>
      <p v-if="summary">Rangkaian saat ini: <strong>{{ summary.currentStreak }}</strong> hari · Terbaik: <strong>{{ summary.bestStreak }}</strong> · Selesai: <strong>{{ summary.totalCompleted }}</strong></p>
      <button class="primary-button" type="button" :disabled="!!busyDate" @click="play(today)">{{ busyDate === today ? 'Memuat…' : 'Mainkan hari ini' }}</button>
    </section>
    <section class="panel-card" aria-label="Arsip tanggal Daily">
      <h3>Arsip tanggal</h3>
      <p v-if="!calendar.length" class="empty-note">Kalender Daily belum dapat dimuat.</p>
      <ul v-else class="archive-list">
        <li v-for="entry in calendar" :key="entry.dateIso">
          <span><strong>{{ entry.dateIso }}</strong> · {{ entry.completed ? '✓ Selesai' : entry.inProgress ? 'Sedang berlangsung' : 'Belum dimainkan' }}<template v-if="entry.inProgress || entry.completed"> · {{ formatDuration(entry.elapsedSeconds) }}</template></span>
          <button class="secondary-button" type="button" :disabled="!!busyDate" @click="play(entry.dateIso)">{{ busyDate === entry.dateIso ? 'Memuat…' : entry.inProgress ? 'Lanjutkan' : 'Mainkan' }}</button>
        </li>
      </ul>
    </section>
  </main>
</template>

<style scoped>
.daily-page { display: grid; gap: 1rem; }
.archive-list { display: grid; gap: .6rem; padding: 0; list-style: none; }
.archive-list li { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: .75rem; padding: .7rem 0; border-bottom: 1px solid var(--color-line); }
</style>
