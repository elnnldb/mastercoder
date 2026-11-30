/**
 * Lab 17-02 — safe merge against prototype pollution
 *
 * Deep-assign own enumerable props from source → target clone.
 * NEVER copy keys: __proto__, prototype, constructor
 * Do not mutate inputs; return new object.
 */

const BLOCKED = new Set(['__proto__', 'prototype', 'constructor'])

export function isSafeKey(key: string): boolean {
  // TODO
  throw new Error('TODO: isSafeKey')
}

export function safeDeepMerge<T extends Record<string, unknown>>(
  target: T,
  source: Record<string, unknown>
): T {
  // TODO
  throw new Error('TODO: safeDeepMerge')
}

export { BLOCKED }
