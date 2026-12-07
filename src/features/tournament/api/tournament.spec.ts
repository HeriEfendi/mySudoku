import { describe, expect, it } from 'vitest'
import { nextTournamentRound, recordTournamentRound, scoreTournamentRound, tournamentMedal, tournamentTotal, type TournamentProgress } from './tournament'

const start: TournamentProgress = { scoringVersion: 1, runId: 'run-1', seed: '42', difficulty: 'medium', roundSeeds: ['10', '20', '30'], results: [null, null, null] }

describe('local tournament scoring', () => {
  it('scores completion, time and hints with the documented caps', () => {
    expect(scoreTournamentRound(true, 0, 0)).toBe(1500)
    expect(scoreTournamentRound(true, 30, 1)).toBe(1399)
    expect(scoreTournamentRound(true, 30000, 0)).toBe(1000)
    expect(scoreTournamentRound(true, 0, 20)).toBe(0)
    expect(scoreTournamentRound(false, 0, 0)).toBe(0)
  })

  it('assigns exact medal thresholds and stores each round once', () => {
    expect(tournamentMedal(1799)).toBeNull()
    expect(tournamentMedal(1800)).toBe('bronze')
    expect(tournamentMedal(3000)).toBe('silver')
    expect(tournamentMedal(4200)).toBe('gold')
    let progress = recordTournamentRound(start, 1, true, 0, 0)
    expect(nextTournamentRound(progress)).toBe(2)
    expect(recordTournamentRound(progress, 1, false, 50, 1)).toBe(progress)
    progress = recordTournamentRound(progress, 2, false, 90, 0)
    progress = recordTournamentRound(progress, 3, true, 1000, 1)
    expect(nextTournamentRound(progress)).toBeNull()
    expect(tournamentTotal(progress)).toBe(2867)
    expect(tournamentMedal(tournamentTotal(progress))).toBe('bronze')
  })
})
