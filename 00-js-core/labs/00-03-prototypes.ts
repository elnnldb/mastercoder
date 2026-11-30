/**
 * Lab 00-03 — prototypes & inheritance
 */

export type Animal = {
  name: string
  speak: () => string
}

/**
 * Create Animal via prototype (no class keyword).
 * dog.speak() => "Woof, I am Rex"
 * Cat overrides speak => "Meow, I am Whiskers"
 * Use Object.create for the chain. Instances must share methods on the prototype
 * (not own-property function copies), except Cat's overridden speak.
 */
export function createDog(name: string): Animal {
  // TODO
  throw new Error('TODO: createDog')
}

export function createCat(name: string): Animal {
  // TODO
  throw new Error('TODO: createCat')
}

/** Return true if `obj` has `key` as own property (not inherited). */
export function hasOwn(obj: object, key: PropertyKey): boolean {
  // TODO
  throw new Error('TODO: hasOwn')
}

/**
 * Dictionary with null prototype so keys like "toString" / "__proto__"
 * do not collide with Object.prototype.
 */
export function createDict<V>(): Record<string, V> {
  // TODO
  throw new Error('TODO: createDict')
}
