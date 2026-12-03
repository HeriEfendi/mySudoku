import { invokeCommand } from '../../../shared/api/ipcError'
import type { ActiveGameSnapshot } from '../../classic/api/ActiveGameSnapshot'
import type { ClassicDifficulty } from '../../classic/api/classicGenerator'

export async function recordGameResult(snapshot: ActiveGameSnapshot, solved: boolean): Promise<void> {
  await invokeCommand('record_game_result', {
    mode: snapshot.mode,
    difficulty: snapshot.difficulty,
    solved,
    timedOut: snapshot.timedOut,
    elapsedSeconds: snapshot.elapsedSeconds,
    hintsUsed: snapshot.hintsUsed,
  }, 'Hasil permainan gagal dicatat.')
}

export type TimedDifficulty = ClassicDifficulty
