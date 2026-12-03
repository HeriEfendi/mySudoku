import { invokeCommand } from '../../../shared/api/ipcError'
import type { ActiveGameSnapshot } from './ActiveGameSnapshot'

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
