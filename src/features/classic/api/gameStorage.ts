import { invokeCommand } from '../../../shared/api/ipcError'
import type { ActiveGameSnapshot } from './ActiveGameSnapshot'
import type { GameModeStatDto } from '../../stats/api/GameModeStatDto'

export const SNAPSHOT_SCHEMA_VERSION = 3

export async function saveActiveGame(snapshot: ActiveGameSnapshot): Promise<void> {
  await invokeCommand<void>(
    'save_active_game',
    { snapshot },
    'Progres gagal disimpan di perangkat ini.',
  )
}

export async function loadActiveGame(mode: string): Promise<ActiveGameSnapshot | null> {
  return invokeCommand<ActiveGameSnapshot | null>(
    'load_active_game',
    { mode },
    'Progres lokal gagal dipulihkan.',
  )
}

export async function deleteActiveGame(mode: string): Promise<void> {
  await invokeCommand<void>(
    'delete_active_game',
    { mode },
    'Data permainan lokal gagal dihapus.',
  )
}

export async function recordClassicCompletion(
  difficulty: string,
  elapsedSeconds: number,
  hintsUsed: number,
): Promise<void> {
  await invokeCommand<void>(
    'record_game_result',
    {
      mode: 'classic',
      difficulty,
      solved: true,
      timedOut: false,
      elapsedSeconds,
      hintsUsed,
    },
    'Statistik penyelesaian gagal disimpan.',
  )
}

export async function loadClassicStats(): Promise<GameModeStatDto[]> {
  return invokeCommand<GameModeStatDto[]>(
    'load_game_stats',
    undefined,
    'Statistik lokal gagal dimuat.',
  )
}
