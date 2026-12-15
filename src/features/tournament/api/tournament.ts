import type { ClassicDifficulty } from '../../classic/api/classicGenerator'

export const TOURNAMENT_PROGRESS_ID = 'local-tournament-v1'
export const TOURNAMENT_ROUND_COUNT = 3
export const TOURNAMENT_SCORING_VERSION = 1
export const TOURNAMENT_TIME_OPTIONS = [
  { seconds: 300, label: '5 Menit', hint: 'Cepat' },
  { seconds: 600, label: '10 Menit', hint: 'Standar' },
  { seconds: 900, label: '15 Menit', hint: 'Santai' },
] as const
export const DEFAULT_TOURNAMENT_ROUND_SECONDS = 600

export interface TournamentRoundResult {
  solved: boolean
  elapsedSeconds: number
  hintsUsed: number
  score: number
}

export interface TournamentProgress {
  scoringVersion: number
  runId: string
  seed: string
  difficulty: ClassicDifficulty
  roundTimeSeconds?: number
  roundSeeds: string[]
  results: Array<TournamentRoundResult | null>
}

export function isValidTournamentProgress(value: TournamentProgress | null): value is TournamentProgress {
  if (!value || typeof value !== 'object' || !Array.isArray(value.roundSeeds) || !Array.isArray(value.results)) return false
  return value.scoringVersion === TOURNAMENT_SCORING_VERSION && typeof value.runId === 'string' && /^tournament-[a-zA-Z0-9_-]+$/.test(value.runId) &&
    /^\d+$/.test(value.seed) && ['easy', 'medium', 'hard', 'expert', 'master', 'extreme'].includes(value.difficulty) &&
    (value.roundTimeSeconds === undefined || (Number.isInteger(value.roundTimeSeconds) && value.roundTimeSeconds >= 60)) &&
    value.roundSeeds.length === TOURNAMENT_ROUND_COUNT && value.roundSeeds.every((seed) => /^\d+$/.test(seed)) &&
    value.results.length === TOURNAMENT_ROUND_COUNT && value.results.every((result) => result === null ||
      (typeof result.solved === 'boolean' && result.elapsedSeconds >= 0 && result.hintsUsed >= 0 && result.score >= 0 && result.score <= 1500))
}

export function scoreTournamentRound(solved: boolean, elapsedSeconds: number, hintsUsed: number): number {
  if (!solved) return 0
  const safeTime = Math.max(0, Math.floor(elapsedSeconds))
  const safeHints = Math.max(0, Math.floor(hintsUsed))
  const timeBonus = Math.max(0, 500 - Math.floor(safeTime / 30))
  return Math.max(0, 1000 + timeBonus - 100 * safeHints)
}

export function tournamentMedal(totalScore: number): 'gold' | 'silver' | 'bronze' | null {
  if (totalScore >= 4200) return 'gold'
  if (totalScore >= 3000) return 'silver'
  if (totalScore >= 1800) return 'bronze'
  return null
}

export function recordTournamentRound(
  progress: TournamentProgress,
  round: number,
  solved: boolean,
  elapsedSeconds: number,
  hintsUsed: number,
): TournamentProgress {
  if (!Number.isInteger(round) || round < 1 || round > TOURNAMENT_ROUND_COUNT) return progress
  const results = [...progress.results]
  if (results[round - 1]) return progress
  results[round - 1] = { solved, elapsedSeconds, hintsUsed, score: scoreTournamentRound(solved, elapsedSeconds, hintsUsed) }
  return { ...progress, results }
}

export function tournamentTotal(progress: TournamentProgress): number {
  return progress.results.reduce((total, result) => total + (result?.score ?? 0), 0)
}

export function nextTournamentRound(progress: TournamentProgress): number | null {
  const next = progress.results.findIndex((result) => result === null)
  return next < 0 ? null : next + 1
}

export function createTournamentProgress(
  seed: string,
  difficulty: ClassicDifficulty,
  roundTimeSeconds: number = DEFAULT_TOURNAMENT_ROUND_SECONDS,
): TournamentProgress {
  const parsed = Number(seed) >>> 0
  const seeds = Array.from({ length: TOURNAMENT_ROUND_COUNT }, (_, index) => String(Math.imul((parsed || 1) + index + 1, 2654435761) >>> 0))
  return {
    scoringVersion: TOURNAMENT_SCORING_VERSION,
    runId: `tournament-${parsed || 1}`,
    seed,
    difficulty,
    roundTimeSeconds,
    roundSeeds: seeds,
    results: Array.from({ length: TOURNAMENT_ROUND_COUNT }, () => null),
  }
}
