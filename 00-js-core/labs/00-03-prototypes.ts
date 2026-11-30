/**
 * Lab 00-03 — prototypes & inheritance
 *
 * Instances share behavior via the prototype chain; own properties hold state.
 * Prefer Object.create over class when you need explicit chain control.
 */

export type Animal = {
  name: string
  speak: () => string
}

/** Shared dog behavior — one function object for all dogs. */
const dogProto = {
  speak(this: Animal): string {
    return `Woof, I am ${this.name}`
  }
}

/**
 * Create Animal via prototype (no class keyword).
 * dog.speak() => "Woof, I am Rex"
 * Cat overrides speak => "Meow, I am Whiskers"
 * Use Object.create for the chain. Instances must share methods on the prototype
 * (not own-property function copies), except Cat's overridden speak.
 */
export function createDog(name: string): Animal {
  const dog = Object.create(dogProto) as Animal
  dog.name = name
  return dog
}

/** Cat proto inherits from dogProto but replaces speak. */
const catProto = Object.create(dogProto) as Animal
catProto.speak = function (this: Animal): string {
  return `Meow, I am ${this.name}`
}

export function createCat(name: string): Animal {
  const cat = Object.create(catProto) as Animal
  cat.name = name
  return cat
}

/** Return true if `obj` has `key` as own property (not inherited). */
export function hasOwn(obj: object, key: PropertyKey): boolean {
  return Object.prototype.hasOwnProperty.call(obj, key)
}

/**
 * Dictionary with null prototype so keys like "toString" / "__proto__"
 * do not collide with Object.prototype.
 */
export function createDict<V>(): Record<string, V> {
  return Object.create(null) as Record<string, V>
}
