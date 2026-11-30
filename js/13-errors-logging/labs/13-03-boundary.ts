/**
 * Lab 13-03 — map domain errors to IPC/API boundary DTOs
 */

import { AppError, NotFoundError, ValidationError, isAppError } from './13-01-app-error'

export type ApiFailure = {
  ok: false
  code: string
  message: string // safe for UI
}

export type ApiSuccess<T> = { ok: true; data: T }
export type ApiResult<T> = ApiSuccess<T> | ApiFailure

/**
 * Catch unknown, map to ApiResult failure.
 * - AppError → its code + message
 * - other → code INTERNAL, message "Internal error" (do not leak e.message)
 */
export function toApiResult<T>(fn: () => T): ApiResult<T> {
  try {
    return { ok: true, data: fn() }
  } catch (e) {
    // Typed domain errors are safe to surface; unknowns become INTERNAL.
    if (isAppError(e)) return { ok: false, code: e.code, message: e.message }
    return { ok: false, code: 'INTERNAL', message: 'Internal error' }
  }
}

export async function toApiResultAsync<T>(fn: () => Promise<T>): Promise<ApiResult<T>> {
  try {
    return { ok: true, data: await fn() }
  } catch (e) {
    if (isAppError(e)) return { ok: false, code: e.code, message: e.message }
    return { ok: false, code: 'INTERNAL', message: 'Internal error' }
  }
}

export { NotFoundError, ValidationError, AppError, isAppError }
