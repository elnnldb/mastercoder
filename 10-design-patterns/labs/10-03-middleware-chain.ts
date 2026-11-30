/**
 * Lab 10-03 — Chain of Responsibility / middleware
 */

export type Ctx = { path: string; headers: Record<string, string>; body?: string }
export type Next = () => Promise<Response>
export type Middleware = (ctx: Ctx, next: Next) => Promise<Response>
export type Response = { status: number; body: string }

/** Compose middlewares left-to-right; final handler last */
export function compose(middlewares: Middleware[], handler: (ctx: Ctx) => Promise<Response>) {
  return async (ctx: Ctx): Promise<Response> => {
    // TODO
    throw new Error('TODO: compose')
  }
}

export const withRequestId: Middleware = async (ctx, next) => {
  // TODO: ensure headers['x-request-id'] exists (uuid-ish string ok); call next
  throw new Error('TODO: withRequestId')
}

export const withTiming: Middleware = async (ctx, next) => {
  // TODO: call next; append " (timed)" to body
  throw new Error('TODO: withTiming')
}
