/**
 * Lab 02-01 — advanced TypeScript types
 * If this file typechecks under strict + your tests pass, you pass.
 */

/** Make all properties deeply readonly (objects recurse; primitives stop). */
export type DeepReadonly<T> = {
  readonly [K in keyof T]: T[K] extends object ? DeepReadonly<T[K]> : T[K]
}

/** Pick properties whose values extend `V` (key remapping drops non-matches). */
export type PickByValue<T, V> = {
  [K in keyof T as T[K] extends V ? K : never]: T[K]
}

/** Extract the resolved type of a Promise (unwrap nested thenables). */
export type AwaitedLike<T> = T extends null | undefined
  ? T
  : T extends PromiseLike<infer U>
    ? AwaitedLike<U>
    : T

/** Brand a string so ScanId cannot be assigned to UserId */
declare const brand: unique symbol
export type Brand<T, B extends string> = T & { readonly [brand]: B }
export type UserId = Brand<string, 'UserId'>
export type ScanId = Brand<string, 'ScanId'>

export function asUserId(s: string): UserId {
  return s as UserId
}
export function asScanId(s: string): ScanId {
  return s as ScanId
}

/** Exhaustiveness check — call in default of switch on discriminated unions */
export function assertNever(x: never): never {
  throw new Error(`Unexpected: ${String(x)}`)
}

export type Shape =
  | { kind: 'circle'; radius: number }
  | { kind: 'rect'; w: number; h: number }

export function area(s: Shape): number {
  switch (s.kind) {
    case 'circle':
      return Math.PI * s.radius * s.radius
    case 'rect':
      return s.w * s.h
    default:
      // If a new Shape variant is added, this becomes a type error.
      return assertNever(s)
  }
}
