import { invokeCommand } from '../../../shared/api/ipcError'

export async function loadContentProgress<T>(contentId: string, fallback: T): Promise<T> {
  const serialized = await invokeCommand<string | null>(
    'load_content_progress',
    { contentId },
    'Progres konten lokal gagal dimuat.',
  )
  if (serialized === null) return fallback
  try { return JSON.parse(serialized) as T }
  catch { throw new Error('Data progres konten lokal rusak.') }
}

export async function saveContentProgress<T>(contentId: string, progress: T): Promise<void> {
  await invokeCommand<void>(
    'save_content_progress',
    { contentId, progressJson: JSON.stringify(progress) },
    'Progres konten gagal disimpan di perangkat ini.',
  )
}
