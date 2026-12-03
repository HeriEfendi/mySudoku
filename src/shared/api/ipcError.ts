import { invoke } from '@tauri-apps/api/core'
import type { IpcErrorCode } from './IpcErrorCode'
import type { IpcErrorDto } from './IpcErrorDto'

const VALID_IPC_ERROR_CODES = new Set<IpcErrorCode>([
  'INVALID_INPUT',
  'INVALID_SEED',
  'INVALID_DIFFICULTY',
  'INVALID_CLUE_TARGET',
  'INVALID_ATTEMPT_LIMIT',
  'INVALID_REQUEST_ID',
  'DUPLICATE_REQUEST_ID',
  'ATTEMPTS_EXHAUSTED',
  'CANCELLED',
  'GENERATION_FAILED',
  'STORAGE_UNSUPPORTED_SCHEMA',
  'STORAGE_CORRUPT_DATA',
  'STORAGE_FAILED',
  'INTERNAL',
])

/** Error terstruktur dari lapisan domain, storage, atau IPC Tauri. */
export class AppIpcError extends Error {
  readonly code: IpcErrorCode
  readonly retryable: boolean
  readonly details: string | null

  constructor(
    code: IpcErrorCode,
    message: string,
    options: { retryable?: boolean; details?: string | null } = {},
  ) {
    super(message)
    this.name = 'AppIpcError'
    this.code = code
    this.retryable = options.retryable ?? false
    this.details = options.details ?? null
  }
}

export function isIpcErrorDto(value: unknown): value is IpcErrorDto {
  if (!value || typeof value !== 'object') return false
  const record = value as Record<string, unknown>
  return (
    typeof record.code === 'string' &&
    VALID_IPC_ERROR_CODES.has(record.code as IpcErrorCode) &&
    typeof record.message === 'string' &&
    typeof record.retryable === 'boolean' &&
    (record.details === null ||
      record.details === undefined ||
      typeof record.details === 'string')
  )
}

export function toAppIpcError(
  error: unknown,
  fallbackMessage = 'Terjadi kegagalan saat memproses permintaan.',
): AppIpcError {
  if (error instanceof AppIpcError) {
    return error
  }
  if (isIpcErrorDto(error)) {
    return new AppIpcError(error.code, error.message, {
      retryable: error.retryable,
      details: error.details ?? null,
    })
  }
  if (error instanceof Error) {
    return new AppIpcError('INTERNAL', error.message || fallbackMessage, {
      retryable: true,
    })
  }
  if (typeof error === 'string' && error.trim().length > 0) {
    return new AppIpcError('INTERNAL', error, { retryable: true })
  }
  return new AppIpcError('INTERNAL', fallbackMessage, { retryable: true })
}

export async function invokeCommand<T>(
  command: string,
  args: Record<string, unknown> | undefined,
  fallbackMessage: string,
): Promise<T> {
  try {
    return await invoke<T>(command, args)
  } catch (error) {
    throw toAppIpcError(error, fallbackMessage)
  }
}
