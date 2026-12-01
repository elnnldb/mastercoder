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
    // Recursive dispatch: each mw gets a next that advances the index.
    let i = 0
    const dispatch = async (): Promise<Response> => {
      if (i >= middlewares.length) return handler(ctx)
      const mw = middlewares[i++]
      if (!mw) return handler(ctx)
      return mw(ctx, dispatch)
    }
    return dispatch()
  }
}

export const withRequestId: Middleware = async (ctx, next) => {
  // Mutate headers in place so downstream sees the id on the same ctx.
  if (!ctx.headers['x-request-id']) {
    ctx.headers['x-request-id'] = `req-${Math.random().toString(36).slice(2)}`
  }
  return next()
}

export const withTiming: Middleware = async (ctx, next) => {
  const res = await next()
  return { ...res, body: `${res.body} (timed)` }
}
