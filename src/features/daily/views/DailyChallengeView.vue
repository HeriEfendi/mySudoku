<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { formatDuration } from '../../../shared/timer/formatDuration'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { loadDailySummary, localIsoDate, openDailyChallenge } from '../api/dailyChallenge'
import type { DailyArchiveEntryDto } from '../api/DailyArchiveEntryDto'
import type { DailySummaryDto } from '../api/DailySummaryDto'

interface CalendarDay {
  day: number
  dateIso: string
  isFuture: boolean
  isToday: boolean
  entry: DailyArchiveEntryDto | null
}

const WEEKDAY_LABELS = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min']
const MIN_YEAR = 2000

const router = useRouter()
const today = localIsoDate()
const [todayYear, todayMonth] = today.split('-').map(Number) as [number, number, number]

const summary = ref<DailySummaryDto | null>(null)
const error = ref('')
const busyDate = ref('')

const viewYear = ref(todayYear)
const viewMonth = ref(todayMonth)
const selectedDate = ref(today)

const entriesMap = computed(
  () => new Map((summary.value?.entries ?? []).map((entry) => [entry.dateIso, entry])),
)

const canGoPrevMonth = computed(
  () => viewYear.value > MIN_YEAR || (viewYear.value === MIN_YEAR && viewMonth.value > 1),
)

const canGoNextMonth = computed(
  () => viewYear.value < todayYear || (viewYear.value === todayYear && viewMonth.value < todayMonth),
)

const daysInViewMonth = computed(() => new Date(viewYear.value, viewMonth.value, 0).getDate())

const leadingEmptyDays = computed(() => {
  const firstDay = new Date(viewYear.value, viewMonth.value - 1, 1).getDay()
  return (firstDay + 6) % 7
})

const monthLabel = computed(() => {
  const formatted = new Intl.DateTimeFormat('id-ID', {
    month: 'long',
    year: 'numeric',
  }).format(new Date(viewYear.value, viewMonth.value - 1, 1))
  return formatted.charAt(0).toUpperCase() + formatted.slice(1)
})

const monthDays = computed<CalendarDay[]>(() => {
  const days: CalendarDay[] = []
  const yearStr = String(viewYear.value).padStart(4, '0')
  const monthStr = String(viewMonth.value).padStart(2, '0')
  for (let day = 1; day <= daysInViewMonth.value; day += 1) {
    const dayStr = String(day).padStart(2, '0')
    const dateIso = `${yearStr}-${monthStr}-${dayStr}`
    days.push({
      day,
      dateIso,
      isFuture: dateIso > today,
      isToday: dateIso === today,
      entry: entriesMap.value.get(dateIso) ?? null,
    })
  }
  return days
})

const monthCompletedCount = computed(
  () => monthDays.value.filter((day) => day.entry?.completed).length,
)

const isMonthComplete = computed(
  () => daysInViewMonth.value > 0 && monthCompletedCount.value === daysInViewMonth.value,
)

const monthProgressPercent = computed(() =>
  daysInViewMonth.value > 0
    ? Math.round((monthCompletedCount.value / daysInViewMonth.value) * 100)
    : 0,
)

const selectedDayInfo = computed(() => {
  const entry = entriesMap.value.get(selectedDate.value) ?? null
  const [y, m, d] = selectedDate.value.split('-').map(Number) as [number, number, number]
  const formattedDate = new Intl.DateTimeFormat('id-ID', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  }).format(new Date(y, m - 1, d))
  return {
    dateIso: selectedDate.value,
    formattedDate,
    entry,
    isFuture: selectedDate.value > today,
  }
})

const playButtonLabel = computed(() => {
  if (busyDate.value === selectedDate.value) return 'Memuat…'
  if (selectedDayInfo.value.entry?.inProgress) return 'Lanjutkan'
  if (selectedDayInfo.value.entry?.completed) return 'Buka Lagi'
  return 'Mainkan'
})

function syncSelectedDateToViewedMonth() {
  if (viewYear.value === todayYear && viewMonth.value === todayMonth) {
    selectedDate.value = today
    return
  }
  const yearStr = String(viewYear.value).padStart(4, '0')
  const monthStr = String(viewMonth.value).padStart(2, '0')
  const lastDay = String(daysInViewMonth.value).padStart(2, '0')
  selectedDate.value = `${yearStr}-${monthStr}-${lastDay}`
}

function prevMonth() {
  if (!canGoPrevMonth.value) return
  if (viewMonth.value === 1) {
    viewYear.value -= 1
    viewMonth.value = 12
  } else {
    viewMonth.value -= 1
  }
  syncSelectedDateToViewedMonth()
}

function nextMonth() {
  if (!canGoNextMonth.value) return
  if (viewMonth.value === 12) {
    viewYear.value += 1
    viewMonth.value = 1
  } else {
    viewMonth.value += 1
  }
  syncSelectedDateToViewedMonth()
}

function selectDay(day: CalendarDay) {
  if (day.isFuture || busyDate.value) return
  selectedDate.value = day.dateIso
}

async function refresh() {
  if (!isTauri()) return
  try {
    summary.value = await loadDailySummary(today)
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Arsip Daily gagal dimuat.').message
  }
}

async function play(date: string) {
  if (!isTauri() || busyDate.value || !date || date > today) return
  busyDate.value = date
  error.value = ''
  try {
    await openDailyChallenge(date, today)
    await router.push({ path: '/classic', query: { mode: 'daily' } })
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Puzzle Daily gagal dibuka.').message
  } finally {
    busyDate.value = ''
  }
}

onMounted(refresh)
</script>

<template>
  <main class="daily-page">
    <StatusBanner v-if="error" kind="error" :message="error" />

    <section class="daily-shell" aria-label="Tantangan Harian">
      <aside
        class="trophy-panel"
        :class="{ 'trophy-panel--unlocked': isMonthComplete }"
        aria-label="Status Piala Bulanan"
      >
        <div class="trophy-panel__header">
          <p class="trophy-panel__eyebrow">TANTANGAN HARIAN · OFFLINE</p>
          <h2>Tantangan Harian</h2>
        </div>

        <div class="trophy-stage">
          <div class="trophy-glow" aria-hidden="true" />
          <svg
            v-if="isMonthComplete"
            class="trophy-svg trophy-svg--unlocked"
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 240 240"
            fill="none"
            role="img"
            :aria-label="`Piala bulan ${monthLabel} telah diraih`"
          >
            <defs>
              <linearGradient id="goldCup" x1="65" y1="35" x2="175" y2="155" gradientUnits="userSpaceOnUse">
                <stop stop-color="#FFF0A6" />
                <stop offset=".35" stop-color="#F5CB58" />
                <stop offset=".7" stop-color="#E9A92E" />
                <stop offset="1" stop-color="#C98220" />
              </linearGradient>

              <linearGradient id="goldBase" x1="80" y1="165" x2="160" y2="215" gradientUnits="userSpaceOnUse">
                <stop stop-color="#FFE99A" />
                <stop offset=".5" stop-color="#E9B443" />
                <stop offset="1" stop-color="#C98220" />
              </linearGradient>

              <linearGradient id="starGold" x1="110" y1="65" x2="135" y2="110" gradientUnits="userSpaceOnUse">
                <stop stop-color="#FFFCE5" />
                <stop offset="1" stop-color="#FFF0B0" />
              </linearGradient>
            </defs>

            <!-- Sparkles -->
            <path
              d="M190 27L195 39L207 44L195 49L190 61L185 49L173 44L185 39L190 27Z"
              fill="#F5CB58"
            />
            <path
              d="M42 112L46 121L55 125L46 129L42 138L38 129L29 125L38 121L42 112Z"
              fill="#F5CB58"
              opacity=".8"
            />
            <path
              d="M187 155L190 162L197 165L190 168L187 175L184 168L177 165L184 162L187 155Z"
              fill="#F5CB58"
              opacity=".8"
            />

            <!-- Handles -->
            <path
              d="M73 57H53C44 57 43 66 46 78C50 97 64 108 83 108"
              stroke="url(#goldCup)"
              stroke-width="10"
              stroke-linecap="round"
            />
            <path
              d="M167 57H187C196 57 197 66 194 78C190 97 176 108 157 108"
              stroke="url(#goldCup)"
              stroke-width="10"
              stroke-linecap="round"
            />

            <!-- Cup -->
            <path
              d="M73 38H167V82C167 121 148 146 120 151C92 146 73 121 73 82V38Z"
              fill="url(#goldCup)"
            />

            <!-- Cup highlight -->
            <path
              d="M80 43H160"
              stroke="#FFF6CE"
              stroke-width="3"
              stroke-linecap="round"
              opacity=".8"
            />

            <!-- Star emblem -->
            <path
              d="M120 59L129 77L149 80L135 94L138 114L120 104L102 114L105 94L91 80L111 77L120 59Z"
              fill="#B87A1D"
              opacity=".35"
            />
            <path
              d="M120 55L129 75L150 77L135 92L139 112L120 102L101 112L105 92L90 77L111 75L120 55Z"
              fill="url(#starGold)"
              stroke="#FFF6D2"
              stroke-width="1.5"
            />

            <!-- Stem -->
            <rect x="111" y="149" width="18" height="25" rx="5" fill="url(#goldBase)" />

            <!-- Upper base -->
            <rect x="94" y="174" width="52" height="12" rx="6" fill="url(#goldBase)" />
            <path
              d="M101 177H139"
              stroke="#FFF1B5"
              stroke-width="2"
              stroke-linecap="round"
              opacity=".7"
            />

            <!-- Main base -->
            <rect x="84" y="190" width="72" height="14" rx="7" fill="url(#goldBase)" />
            <path
              d="M94 194H146"
              stroke="#FFF1B5"
              stroke-width="2"
              stroke-linecap="round"
              opacity=".7"
            />

            <!-- Ground shadow -->
            <ellipse cx="120" cy="211" rx="58" ry="5" fill="#F5CB58" opacity=".14" />
          </svg>

          <svg
            v-else
            class="trophy-svg"
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 240 240"
            fill="none"
            role="img"
            :aria-label="`Piala bulan ${monthLabel} belum diraih, ${monthCompletedCount} dari ${daysInViewMonth} bintang`"
          >
            <defs>
              <linearGradient id="cup" x1="65" y1="40" x2="170" y2="160" gradientUnits="userSpaceOnUse">
                <stop stop-color="#C6DEDA" stop-opacity=".68" />
                <stop offset="1" stop-color="#8DAEAA" stop-opacity=".35" />
              </linearGradient>

              <linearGradient id="base" x1="80" y1="170" x2="160" y2="220" gradientUnits="userSpaceOnUse">
                <stop stop-color="#C6DEDA" stop-opacity=".55" />
                <stop offset="1" stop-color="#8DAEAA" stop-opacity=".32" />
              </linearGradient>
            </defs>

            <!-- Ground shadow -->
            <ellipse cx="120" cy="222" rx="66" ry="5" fill="#A9C8C3" opacity=".10" />

            <!-- Trophy handles -->
            <path
              d="M73 59H56C48 59 46 65 47 73C49 94 63 107 84 108"
              stroke="#A9C8C3"
              stroke-width="9"
              stroke-linecap="round"
              opacity=".48"
            />
            <path
              d="M167 59H184C192 59 194 65 193 73C191 94 177 107 156 108"
              stroke="#A9C8C3"
              stroke-width="9"
              stroke-linecap="round"
              opacity=".48"
            />

            <!-- Trophy cup -->
            <path
              d="M73 42H167V83C167 121 148 146 120 150C92 146 73 121 73 83V42Z"
              fill="url(#cup)"
            />

            <!-- Trophy top edge -->
            <path
              d="M76 42H164"
              stroke="#D0E2DF"
              stroke-width="2"
              stroke-linecap="round"
              opacity=".45"
            />

            <!-- Star -->
            <path
              d="M120 62L126 76L141 78L130 88L133 103L120 96L107 103L110 88L99 78L114 76L120 62Z"
              fill="#D2E3E0"
              opacity=".58"
            />

            <!-- Stem -->
            <rect x="111" y="149" width="18" height="24" rx="5" fill="#A9C8C3" opacity=".48" />

            <!-- Upper pedestal -->
            <rect x="94" y="174" width="52" height="11" rx="5.5" fill="url(#base)" />

            <!-- Lower pedestal -->
            <rect x="86" y="189" width="68" height="12" rx="6" fill="url(#base)" />

            <!-- Lock badge -->
            <circle
              cx="170"
              cy="148"
              r="23"
              fill="#8FAEAA"
              fill-opacity=".20"
              stroke="#B8D1CD"
              stroke-opacity=".48"
              stroke-width="2"
            />
            <path
              d="M162 146V141C162 136 166 133 170 133C174 133 178 136 178 141V146"
              stroke="#D0E1DE"
              stroke-width="3"
              stroke-linecap="round"
              opacity=".65"
            />
            <rect
              x="159"
              y="145"
              width="22"
              height="17"
              rx="4"
              fill="#D0E1DE"
              fill-opacity=".65"
            />
            <circle cx="170" cy="152" r="2.5" fill="#557F7B" />
            <path d="M170 154V157" stroke="#557F7B" stroke-width="2" stroke-linecap="round" />
          </svg>

          <p v-if="isMonthComplete" class="trophy-status trophy-status--unlocked">
            Piala {{ monthLabel }} Diraih!
          </p>

          <div class="month-progress" aria-label="Progres bulan ini">
            <div class="month-progress__bar">
              <div
                class="month-progress__fill"
                :style="{ width: `${monthProgressPercent}%` }"
              />
            </div>
            <span class="month-progress__label">
              ★ {{ monthCompletedCount }} / {{ daysInViewMonth }} bintang
            </span>
          </div>
        </div>

        <dl v-if="summary" class="streak-grid">
          <div>
            <dt>Rangkaian</dt>
            <dd>{{ summary.currentStreak }} hari</dd>
          </div>
          <div>
            <dt>Terbaik</dt>
            <dd>{{ summary.bestStreak }} hari</dd>
          </div>
          <div>
            <dt>Total Selesai</dt>
            <dd>{{ summary.totalCompleted }}</dd>
          </div>
        </dl>
      </aside>

      <section class="calendar-panel" aria-label="Kalender Tantangan Harian">
        <header class="calendar-header">
          <button
            class="nav-circle-button"
            type="button"
            aria-label="Bulan sebelumnya"
            :disabled="!canGoPrevMonth"
            @click="prevMonth"
          >
            ←
          </button>

          <div class="calendar-header__title">
            <h3>{{ monthLabel }}</h3>
            <p class="star-counter" aria-label="Total bintang bulan ini">
              <span class="star-icon" aria-hidden="true">★</span>
              <strong>{{ monthCompletedCount }}/{{ daysInViewMonth }}</strong>
            </p>
          </div>

          <button
            class="nav-circle-button"
            type="button"
            aria-label="Bulan berikutnya"
            :disabled="!canGoNextMonth"
            @click="nextMonth"
          >
            →
          </button>
        </header>

        <div class="calendar-weekdays" aria-hidden="true">
          <span v-for="label in WEEKDAY_LABELS" :key="label">{{ label }}</span>
        </div>

        <div class="calendar-grid" role="grid" :aria-label="`Tanggal ${monthLabel}`">
          <span
            v-for="blank in leadingEmptyDays"
            :key="`blank-${blank}`"
            class="calendar-blank"
            aria-hidden="true"
          />

          <button
            v-for="day in monthDays"
            :key="day.dateIso"
            type="button"
            class="day-cell"
            :class="{
              'day-cell--selected': selectedDate === day.dateIso,
              'day-cell--completed': day.entry?.completed,
              'day-cell--in-progress': day.entry?.inProgress,
              'day-cell--today': day.isToday,
              'day-cell--future': day.isFuture,
            }"
            :disabled="day.isFuture || !!busyDate"
            :aria-pressed="selectedDate === day.dateIso"
            :aria-label="
              `${day.dateIso}${day.isToday ? ', hari ini' : ''}${
                day.entry?.completed
                  ? ', selesai'
                  : day.entry?.inProgress
                    ? ', sedang berlangsung'
                    : day.isFuture
                      ? ', belum tersedia'
                      : ', belum dimainkan'
              }`
            "
            @click="selectDay(day)"
          >
            <span class="day-cell__number">{{ day.day }}</span>
            <span
              v-if="day.entry?.completed"
              class="day-cell__badge day-cell__badge--star"
              aria-hidden="true"
            >
              ★
            </span>
            <span
              v-else-if="day.entry?.inProgress"
              class="day-cell__badge day-cell__badge--progress"
              aria-hidden="true"
            >
              •
            </span>
          </button>
        </div>

        <footer class="calendar-footer">
          <p class="selected-meta">
            <strong>{{ selectedDayInfo.formattedDate }}</strong>
            <span aria-hidden="true"> · </span>
            <template v-if="selectedDayInfo.entry?.completed">
              ✓ Selesai ({{ formatDuration(selectedDayInfo.entry.elapsedSeconds) }})
            </template>
            <template v-else-if="selectedDayInfo.entry?.inProgress">
              Sedang berlangsung ({{ formatDuration(selectedDayInfo.entry.elapsedSeconds) }})
            </template>
            <template v-else-if="selectedDayInfo.isFuture">Belum tersedia</template>
            <template v-else>Belum dimainkan</template>
          </p>

          <button
            class="primary-button play-button"
            type="button"
            :disabled="!!busyDate || !selectedDate || selectedDayInfo.isFuture"
            @click="play(selectedDate)"
          >
            {{ playButtonLabel }}
          </button>
        </footer>
      </section>
    </section>
  </main>
</template>

<style scoped>
.daily-page {
  display: grid;
  gap: 1rem;
}

.daily-shell {
  display: grid;
  grid-template-columns: minmax(16rem, 1fr) minmax(20rem, 1.35fr);
  overflow: hidden;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.trophy-panel {
  position: relative;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1.25rem;
  padding: clamp(1.25rem, 3vw, 1.75rem);
  background: linear-gradient(155deg, #165f5a 0%, #0f3f45 60%, #132c33 100%);
  color: #f3faf8;
}

.trophy-panel--unlocked {
  background: linear-gradient(155deg, #196e66 0%, #154d4e 55%, #1d393d 100%);
}

.trophy-panel__header h2 {
  margin: 0;
  font-size: clamp(1.35rem, 2.5vw, 1.65rem);
}

.trophy-panel__eyebrow {
  margin: 0 0 0.25rem;
  color: rgb(220 239 235 / 78%);
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.1em;
}

.trophy-stage {
  position: relative;
  display: grid;
  justify-items: center;
  gap: 0.75rem;
  padding: 0.5rem 0;
  text-align: center;
}

.trophy-glow {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 9.5rem;
  height: 9.5rem;
  border-radius: 999px;
  background: radial-gradient(circle, rgb(132 208 192 / 28%) 0%, transparent 72%);
  transform: translate(-50%, -62%);
  pointer-events: none;
}

.trophy-panel--unlocked .trophy-glow {
  background: radial-gradient(circle, rgb(251 191 36 / 36%) 0%, transparent 72%);
}

.trophy-svg {
  position: relative;
  width: 9.5rem;
  height: 9.5rem;
  filter: drop-shadow(0 8px 18px rgb(0 0 0 / 28%));
  transition: transform 0.2s ease;
}

.trophy-svg--unlocked {
  transform: scale(1.04);
}

.trophy-status {
  margin: 0;
  max-width: 24ch;
  color: rgb(237 244 242 / 86%);
  font-size: 0.88rem;
  line-height: 1.4;
}

.trophy-status--unlocked {
  color: #fde68a;
  font-weight: 700;
}

.month-progress {
  display: grid;
  gap: 0.35rem;
  width: 100%;
  max-width: 15rem;
}

.month-progress__bar {
  height: 0.45rem;
  overflow: hidden;
  border-radius: 999px;
  background: rgb(255 255 255 / 18%);
}

.month-progress__fill {
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, #84d0c0, #fbbf24);
  transition: width 0.25s ease;
}

.month-progress__label {
  color: rgb(237 244 242 / 90%);
  font-size: 0.8rem;
  font-weight: 600;
}

.streak-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.5rem;
  margin: 0;
  padding-top: 0.9rem;
  border-top: 1px solid rgb(255 255 255 / 16%);
  text-align: center;
}

.streak-grid dt {
  color: rgb(220 239 235 / 72%);
  font-size: 0.72rem;
}

.streak-grid dd {
  margin: 0.15rem 0 0;
  font-size: 0.95rem;
  font-weight: 700;
}

.calendar-panel {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1rem;
  padding: clamp(1.15rem, 3vw, 1.65rem);
}

.calendar-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.calendar-header__title {
  display: grid;
  justify-items: center;
  gap: 0.2rem;
  text-align: center;
}

.calendar-header__title h3 {
  margin: 0;
  font-size: 1.1rem;
  font-weight: 750;
}

.star-counter {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.86rem;
}

.star-icon {
  color: #eab308;
  font-size: 1rem;
  line-height: 1;
}

.nav-circle-button {
  display: inline-flex;
  width: 2.35rem;
  height: 2.35rem;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--color-line);
  border-radius: 999px;
  background: var(--color-surface-muted);
  color: var(--color-ink);
  font-weight: 700;
  transition: background-color 0.15s ease, opacity 0.15s ease;
}

.nav-circle-button:hover:not(:disabled) {
  background: var(--color-accent-soft);
}

.nav-circle-button:disabled {
  cursor: not-allowed;
  opacity: 0.38;
}

.calendar-weekdays,
.calendar-grid {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 0.35rem;
}

.calendar-weekdays {
  color: var(--color-ink-muted);
  font-size: 0.76rem;
  font-weight: 700;
  text-align: center;
}

.calendar-blank {
  min-height: 2.55rem;
}

.day-cell {
  position: relative;
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  min-height: 2.55rem;
  padding: 0.2rem;
  border: 1px solid transparent;
  border-radius: 999px;
  background: transparent;
  color: var(--color-ink);
  font-weight: 600;
  transition:
    background-color 0.15s ease,
    border-color 0.15s ease,
    color 0.15s ease;
}

.day-cell:hover:not(:disabled):not(.day-cell--selected) {
  background: var(--color-surface-muted);
}

.day-cell--today:not(.day-cell--selected) {
  border-color: var(--color-accent);
}

.day-cell--completed:not(.day-cell--selected) {
  background: var(--color-accent-soft);
  color: var(--color-ink);
}

.day-cell--in-progress:not(.day-cell--selected) {
  border-style: dashed;
  border-color: var(--color-selected-ring);
}

.day-cell--selected {
  background: var(--color-accent);
  color: var(--color-accent-ink);
  font-weight: 750;
}

.day-cell--future,
.day-cell:disabled {
  cursor: not-allowed;
  color: var(--color-ink-muted);
  opacity: 0.38;
}

.day-cell__number {
  font-size: 0.92rem;
  line-height: 1.1;
}

.day-cell__badge {
  position: absolute;
  bottom: 0.12rem;
  font-size: 0.62rem;
  line-height: 1;
}

.day-cell__badge--star {
  color: #eab308;
}

.day-cell--selected .day-cell__badge--star {
  color: #fde047;
}

.day-cell__badge--progress {
  color: var(--color-selected-ring);
}

.calendar-footer {
  display: grid;
  gap: 0.75rem;
  padding-top: 0.5rem;
  border-top: 1px solid var(--color-line);
}

.selected-meta {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.86rem;
  text-align: center;
}

.selected-meta strong {
  color: var(--color-ink);
}

.play-button {
  width: 100%;
  min-height: 2.85rem;
}

@media (max-width: 760px) {
  .daily-shell {
    grid-template-columns: 1fr;
  }
}
</style>
