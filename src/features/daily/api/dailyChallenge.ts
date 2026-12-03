import { invokeCommand } from '../../../shared/api/ipcError'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import type { DailySummaryDto } from './DailySummaryDto'

export function localIsoDate(date = new Date()): string {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
}

export async function loadDailySummary(todayIso: string): Promise<DailySummaryDto> {
  return invokeCommand('load_daily_summary', { todayIso }, 'Arsip Daily gagal dimuat.')
}

export async function openDailyChallenge(dateIso: string, todayIso: string): Promise<ActiveGameSnapshot> {
  return invokeCommand(
    'open_daily_challenge',
    { dateIso, todayIso, requestId: crypto.randomUUID() },
    'Puzzle Daily gagal dibuka.',
  )
}
