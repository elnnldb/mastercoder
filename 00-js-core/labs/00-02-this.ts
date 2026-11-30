/**
 * Lab 00-02 — this binding
 *
 * `this` is decided by call site (or bind/arrow), not by where the function
 * was defined — except arrows, which lexically capture this.
 */

export type Greeter = {
  name: string
  greet: (this: Greeter, greeting: string) => string
  greetLater: (this: Greeter, greeting: string, ms: number) => Promise<string>
}

/** Build a greeter that returns `${greeting}, ${this.name}!` */
export function createGreeter(name: string): Greeter {
  return {
    name,
    greet(greeting: string) {
      return `${greeting}, ${this.name}!`
    },
    greetLater(greeting: string, ms: number) {
      // Capture the receiver now; setTimeout would otherwise lose `this`.
      const self = this
      return new Promise((resolve) => {
        setTimeout(() => resolve(self.greet(greeting)), ms)
      })
    }
  }
}

type AnyFn = (...args: never[]) => unknown

/**
 * Soft-bind: if called with null/undefined this (or globalThis), use `context`.
 * If called as a method on another object, use that object as this.
 * Returns a plain function (no required `this`) so unbound calls typecheck.
 */
export function softBind<T extends AnyFn>(
  fn: T,
  context: ThisParameterType<T>
): (...args: Parameters<T>) => ReturnType<T> {
  return function (this: unknown, ...args: Parameters<T>): ReturnType<T> {
    const unbound =
      this === null || this === undefined || this === globalThis
    const receiver = (unbound ? context : this) as ThisParameterType<T>
    return (fn as (...a: Parameters<T>) => ReturnType<T>).apply(receiver, args)
  }
}

/** Extract method without losing this — return a bound function. */
export function borrowMethod<O extends object, K extends keyof O>(
  obj: O,
  key: K
): O[K] extends (...args: infer A) => infer R ? (...args: A) => R : never {
  const method = obj[key]
  if (typeof method !== 'function') {
    throw new TypeError(`Property ${String(key)} is not a function`)
  }
  // Function.prototype.bind locks the receiver permanently.
  return (method as (...args: unknown[]) => unknown).bind(obj) as O[K] extends (
    ...args: infer A
  ) => infer R
    ? (...args: A) => R
    : never
}
