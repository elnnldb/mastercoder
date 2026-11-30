/**
 * Lab 11-01 — compose / pipe / curry
 */

/** compose(f, g, h)(x) === f(g(h(x))) */
export function compose<T>(...fns: Array<(x: T) => T>): (x: T) => T {
  // Right-to-left: last fn runs first.
  return (x) => fns.reduceRight((acc, fn) => fn(acc), x)
}

/** pipe(x, f, g, h) === h(g(f(x))) */
export function pipe<T>(x: T, ...fns: Array<(v: T) => T>): T {
  // Left-to-right: first fn runs first.
  return fns.reduce((acc, fn) => fn(acc), x)
}

/** curry a 2-arg function */
export function curry2<A, B, R>(fn: (a: A, b: B) => R): (a: A) => (b: B) => R {
  return (a) => (b) => fn(a, b)
}

export const trim = (s: string) => s.trim()
export const lower = (s: string) => s.toLowerCase()
export const slugify = (s: string) => s.replace(/\s+/g, '-')
