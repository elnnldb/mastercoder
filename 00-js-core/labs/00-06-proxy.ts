/**
 * Lab 00-06 — Proxy & Reflect
 *
 * Proxy intercepts fundamental operations; Reflect forwards the default
 * behavior so you do not break invariants when wrapping.
 */

/**
 * Observable: wrap target so every set notifies listener(prop, value).
 * Gets must still work via Reflect.
 */
export function observable<T extends object>(
  target: T,
  listener: (prop: string | symbol, value: unknown) => void
): T {
  return new Proxy(target, {
    get(obj, prop, receiver) {
      return Reflect.get(obj, prop, receiver)
    },
    set(obj, prop, value, receiver) {
      const ok = Reflect.set(obj, prop, value, receiver)
      if (ok) listener(prop, value)
      return ok
    }
  })
}

/**
 * Readonly view: get works, set/deleteProperty throw TypeError.
 */
export function readonly<T extends object>(target: T): T {
  return new Proxy(target, {
    get(obj, prop, receiver) {
      return Reflect.get(obj, prop, receiver)
    },
    set() {
      throw new TypeError('Cannot set property on readonly proxy')
    },
    deleteProperty() {
      throw new TypeError('Cannot delete property on readonly proxy')
    }
  })
}

/**
 * NegativeArray: arr[-1] returns last element (Python-style).
 * Positive indices behave normally. Setting via negative index should set the mapped index.
 */
export function negativeArray<T>(arr: T[]): T[] {
  const mapIndex = (prop: string | symbol): string | symbol => {
    if (typeof prop === 'string' && /^-?\d+$/.test(prop)) {
      const i = Number(prop)
      if (i < 0) return String(arr.length + i)
    }
    return prop
  }

  return new Proxy(arr, {
    get(obj, prop, receiver) {
      return Reflect.get(obj, mapIndex(prop), receiver)
    },
    set(obj, prop, value, receiver) {
      return Reflect.set(obj, mapIndex(prop), value, receiver)
    }
  })
}
