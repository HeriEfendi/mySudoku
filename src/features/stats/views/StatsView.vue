<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { formatDuration } from '../../../shared/timer/formatDuration'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import { classicDifficultyLabel } from '../../classic/api/classicGenerator'
import { loadClassicStats } from '../../classic/api/gameStorage'
import { loadDailySummary, localIsoDate } from '../../daily/api/dailyChallenge'
import type { DailySummaryDto } from '../../daily/api/DailySummaryDto'
import {
  CARD_COLLECTION_ID,
  CARD_COLLECTION_LEVELS,
  EMPTY_CARD_COLLECTION_PROGRESS,
  type CardCollectionProgress,
} from '../../collections/api/cardCollection'
import { loadContentProgress } from '../../collections/api/contentProgress'
import {
  CITY_CAMPAIGN_PROGRESS_ID,
  type CityCampaignProgress,
} from '../../cityAdventure/api/cityCampaign'
import {
  TOURNAMENT_PROGRESS_ID,
  tournamentMedal,
  tournamentTotal,
  type TournamentProgress,
} from '../../tournament/api/tournament'
import type { GameModeStatDto } from '../api/GameModeStatDto'

const MODE_LABELS: Record<string, string> = {
  classic: 'Classic',
  daily: 'Daily Challenge',
  timed: 'Tantangan Waktu',
  killer: 'Killer Sudoku',
}

const stats = ref<GameModeStatDto[]>([])
const daily = ref<DailySummaryDto | null>(null)
const collectionCount = ref(0)
const cityLevelsCount = ref(0)
const cityAchievementsCount = ref(0)
const tournamentSummary = ref('')
const error = ref('')
const loading = ref(false)

const totals = computed(() =>
  stats.value.reduce(
    (acc, item) => ({
      completed: acc.completed + item.completedCount,
      timedOut: acc.timedOut + item.timedOutCount,
      seconds: acc.seconds + item.totalTimeSeconds,
      hints: acc.hints + item.totalHintsUsed,
    }),
    { completed: 0, timedOut: 0, seconds: 0, hints: 0 },
  ),
)

const groupedModes = computed(() => {
  const order = ['classic', 'killer', 'daily', 'timed']
  const present = new Set(stats.value.map((item) => item.mode))
  return order
    .filter((mode) => present.has(mode))
    .map((mode) => ({
      mode,
      label: MODE_LABELS[mode] ?? mode,
      rows: stats.value.filter((item) => item.mode === mode),
    }))
})

async function loadAllStats() {
  if (!isTauri()) return
  loading.value = true
  error.value = ''
  try {
    const [loadedStats, dailySummary, collection, campaign, tournament] = await Promise.all([
      loadClassicStats(),
      loadDailySummary(localIsoDate()),
      loadContentProgress<CardCollectionProgress>(CARD_COLLECTION_ID, EMPTY_CARD_COLLECTION_PROGRESS),
      loadContentProgress<CityCampaignProgress | null>(CITY_CAMPAIGN_PROGRESS_ID, null),
      loadContentProgress<TournamentProgress | null>(TOURNAMENT_PROGRESS_ID, null),
    ])
    stats.value = loadedStats
    daily.value = dailySummary
    collectionCount.value = Array.isArray(collection.completedLevels) ? collection.completedLevels.length : 0
    if (campaign) {
      cityLevelsCount.value = Object.values(campaign.completedLevelsByCity).reduce(
        (sum, list) => sum + list.length,
        0,
      )
      cityAchievementsCount.value = campaign.achievements.length
    }
    if (tournament) {
      const doneRounds = tournament.results.filter((item) => item !== null).length
      const total = tournamentTotal(tournament)
      const medal = doneRounds === 3 ? tournamentMedal(total) : null
      tournamentSummary.value =
        doneRounds === 3
          ? `Selesai (${total} poin${medal ? `, medali ${medal}` : ''})`
          : `Ronde ${doneRounds} / 3 selesai (${total} poin)`
    }
  } catch (cause) {
    error.value = toAppIpcError(cause, 'Statistik lokal gagal dimuat.').message
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  void loadAllStats()
})
</script>

<template>
  <main class="stats-page">
    <StatusBanner v-if="error" kind="error" :message="error" />

    <section class="panel-card">
      <p class="eyebrow">STATISTIK LOKAL · OFFLINE</p>
      <h2>Ringkasan Permainan</h2>
      <div class="summary-grid">
        <div class="summary-item">
          <span>Total selesai</span>
          <strong>{{ totals.completed }}</strong>
        </div>
        <div class="summary-item">
          <span>Total waktu main</span>
          <strong>{{ formatDuration(totals.seconds) }}</strong>
        </div>
        <div class="summary-item">
          <span>Total petunjuk</span>
          <strong>{{ totals.hints }}</strong>
        </div>
        <div class="summary-item">
          <span>Waktu habis (Timed)</span>
          <strong>{{ totals.timedOut }}</strong>
        </div>
      </div>
    </section>

    <section class="grid-two">
      <div class="panel-card">
        <h3>Daily Challenge</h3>
        <p v-if="daily" class="meta-line">
          Rangkaian saat ini: <strong>{{ daily.currentStreak }}</strong> hari · Terbaik:
          <strong>{{ daily.bestStreak }}</strong> hari · Total tanggal selesai:
          <strong>{{ daily.totalCompleted }}</strong>
        </p>
        <p v-else class="empty-note">Belum ada data Daily tersimpan.</p>
      </div>

      <div class="panel-card">
        <h3>Konten Lokal</h3>
        <ul class="content-list">
          <li>
            <span>Koleksi Kartu (Geometri Kecil)</span>
            <strong>{{ collectionCount }} / {{ CARD_COLLECTION_LEVELS.length }}</strong>
          </li>
          <li>
            <span>Petualangan Kota</span>
            <strong>{{ cityLevelsCount }} / 2500 level · {{ cityAchievementsCount }} / 50 kota</strong>
          </li>
          <li>
            <span>Turnamen Lokal</span>
            <strong>{{ tournamentSummary || 'Belum dimulai' }}</strong>
          </li>
        </ul>
      </div>
    </section>

    <section class="panel-card">
      <h3>Rincian per Mode &amp; Kesulitan</h3>
      <p v-if="loading" class="empty-note">Memuat statistik…</p>
      <p v-else-if="groupedModes.length === 0" class="empty-note">
        Belum ada permainan selesai yang tercatat di perangkat ini.
      </p>
      <div v-else class="mode-groups">
        <article v-for="group in groupedModes" :key="group.mode" class="mode-group">
          <h4>{{ group.label }}</h4>
          <ul class="stats-rows">
            <li v-for="row in group.rows" :key="`${row.mode}-${row.difficulty}`">
              <span class="row-title">{{ classicDifficultyLabel(row.difficulty) }}</span>
              <span class="row-metrics">
                <strong>{{ row.completedCount }}× selesai</strong>
                <template v-if="row.timedOutCount > 0"> · {{ row.timedOutCount }}× habis waktu</template>
                · Terbaik: {{ row.bestTimeSeconds !== null ? formatDuration(row.bestTimeSeconds) : '—' }}
                · Total: {{ formatDuration(row.totalTimeSeconds) }}
                · Petunjuk: {{ row.totalHintsUsed }}
              </span>
            </li>
          </ul>
        </article>
      </div>
    </section>
  </main>
</template>

<style scoped>
.stats-page {
  display: grid;
  gap: 1rem;
}

.panel-card {
  padding: clamp(1rem, 3vw, 1.45rem);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.eyebrow {
  margin: 0 0 0.25rem;
  color: var(--color-ink-muted);
  font-size: 0.7rem;
  font-weight: 750;
  letter-spacing: 0.1em;
}

.panel-card h2,
.panel-card h3,
.mode-group h4 {
  margin: 0 0 0.6rem;
}

.summary-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(9rem, 1fr));
  gap: 0.75rem;
}

.summary-item {
  display: grid;
  gap: 0.25rem;
  padding: 0.75rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-canvas);
}

.summary-item span,
.meta-line,
.empty-note {
  margin: 0;
  color: var(--color-ink-muted);
  font-size: 0.86rem;
}

.summary-item strong {
  font-size: 1.35rem;
  color: var(--color-accent);
}

.grid-two {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1rem;
}

.content-list,
.stats-rows {
  display: grid;
  gap: 0.5rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.content-list li,
.stats-rows li {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 0.5rem 1rem;
  padding: 0.55rem 0.75rem;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-sm);
  background: var(--color-canvas);
  font-size: 0.86rem;
}

.mode-groups {
  display: grid;
  gap: 1rem;
}

.row-title {
  font-weight: 700;
}

.row-metrics {
  color: var(--color-ink-muted);
}

@media (max-width: 760px) {
  .grid-two {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
