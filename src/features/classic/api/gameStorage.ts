import { invoke } from '@tauri-apps/api/core'
import type { ActiveGameSnapshot } from './ActiveGameSnapshot'

export async function saveActiveGame(snapshot: ActiveGameSnapshot): Promise<void> {
  await invoke('save_active_game', { snapshot })
}

export async function loadActiveGame(mode: string): Promise<ActiveGameSnapshot | null> {
  return invoke<ActiveGameSnapshot | null>('load_active_game', { mode })
}

export async function deleteActiveGame(mode: string): Promise<void> {
  await invoke('delete_active_game', { mode })
}
