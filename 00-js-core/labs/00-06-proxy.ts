/**
 * Lab 00-06 — Proxy & Reflect
 */

/**
 * Observable: wrap target so every set notifies listener(prop, value).
 * Gets must still work via Reflect.
 */
export function observable<T extends object>(
  target: T,
  listener: (prop: string | symbol, value: unknown) => void
): T {
  // TODO
  throw new Error('TODO: observable')
}

/**
 * Readonly view: get works, set/deleteProperty throw TypeError.
 */
export function readonly<T extends object>(target: T): T {
  // TODO
  throw new Error('TODO: readonly')
}

/**
 * NegativeArray: arr[-1] returns last element (Python-style).
 * Positive indices behave normally. Setting via negative index should set the mapped index.
 */
export function negativeArray<T>(arr: T[]): T[] {
  // TODO
  throw new Error('TODO: negativeArray')
}
