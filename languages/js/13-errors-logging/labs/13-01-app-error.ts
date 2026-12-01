/**
 * Lab 13-01 — typed errors + cause chain
 */

export class AppError extends Error {
  readonly code: string
  override readonly cause?: unknown

  constructor(message: string, code: string, cause?: unknown) {
    // Preserve cause for chain walking; name helps `instanceof` / logs.
    super(message)
    this.name = 'AppError'
    this.code = code
    if (cause !== undefined) this.cause = cause
  }
}

export class NotFoundError extends AppError {
  constructor(resource: string, id: string, cause?: unknown) {
    // Stable NOT_FOUND code + human message for UI/API boundaries.
    super(`${resource} ${id} not found`, 'NOT_FOUND', cause)
    this.name = 'NotFoundError'
  }
}

export class ValidationError extends AppError {
  constructor(message: string, cause?: unknown) {
    super(message, 'VALIDATION', cause)
    this.name = 'ValidationError'
  }
}

export function isAppError(e: unknown): e is AppError {
  // Prefer instanceof so subclasses count as AppError.
  return e instanceof AppError
}

/** Walk cause chain; return codes from outer to inner AppErrors */
export function errorChainCodes(e: unknown): string[] {
  const codes: string[] = []
  let cur: unknown = e
  // Follow `.cause` while nodes are AppErrors (outer → inner).
  while (isAppError(cur)) {
    codes.push(cur.code)
    cur = cur.cause
  }
  return codes
}
