/**
 * Lab 00-02 — this binding
 */

export type Greeter = {
  name: string
  greet: (this: Greeter, greeting: string) => string
  greetLater: (this: Greeter, greeting: string, ms: number) => Promise<string>
}

/** Build a greeter that returns `${greeting}, ${this.name}!` */
export function createGreeter(name: string): Greeter {
  // TODO: implement greet and greetLater (setTimeout + Promise).
  // greetLater must keep correct `this` even after delay.
  throw new Error('TODO: createGreeter')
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
  // TODO
  throw new Error('TODO: softBind')
}

/** Extract method without losing this — return a bound function. */
export function borrowMethod<O extends object, K extends keyof O>(
  obj: O,
  key: K
): O[K] extends (...args: infer A) => infer R ? (...args: A) => R : never {
  // TODO
  throw new Error('TODO: borrowMethod')
}
