import { invokeCommand } from '../../../shared/api/ipcError'
import type { ActiveGameSnapshot } from './ActiveGameSnapshot'
import type { ClassicDifficultyStatDto } from './ClassicDifficultyStatDto'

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
    'record_classic_completion',
    { difficulty, elapsedSeconds, hintsUsed },
    'Statistik penyelesaian gagal disimpan.',
  )
}

export async function loadClassicStats(): Promise<ClassicDifficultyStatDto[]> {
  return invokeCommand<ClassicDifficultyStatDto[]>(
    'load_classic_stats',
    undefined,
    'Statistik lokal gagal dimuat.',
  )
}
