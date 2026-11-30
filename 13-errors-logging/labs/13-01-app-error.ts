/**
 * Lab 13-01 — typed errors + cause chain
 */

export class AppError extends Error {
  readonly code: string
  override readonly cause?: unknown

  constructor(message: string, code: string, cause?: unknown) {
    // TODO: super, name='AppError', assign code/cause
    super(message)
    throw new Error('TODO: AppError')
  }
}

export class NotFoundError extends AppError {
  constructor(resource: string, id: string, cause?: unknown) {
    // TODO: code NOT_FOUND, message like `Scan 2690 not found` for resource Scan
    super('', '', cause)
    throw new Error('TODO: NotFoundError')
  }
}

export class ValidationError extends AppError {
  constructor(message: string, cause?: unknown) {
    // TODO: code VALIDATION
    super(message, '', cause)
    throw new Error('TODO: ValidationError')
  }
}

export function isAppError(e: unknown): e is AppError {
  // TODO
  throw new Error('TODO: isAppError')
}

/** Walk cause chain; return codes from outer to inner AppErrors */
export function errorChainCodes(e: unknown): string[] {
  // TODO
  throw new Error('TODO: errorChainCodes')
}
