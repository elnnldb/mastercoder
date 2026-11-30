/**
 * Lab 02-01 — advanced TypeScript types
 * If this file typechecks under strict + your tests pass, you pass.
 */

/** Make all properties deeply readonly */
export type DeepReadonly<T> = {
  // TODO: recursive mapped type
  readonly [K in keyof T]: T[K]
}

/** Pick properties whose values extend `V` */
export type PickByValue<T, V> = {
  // TODO
  [K in keyof T]: T[K]
}

/** Extract the resolved type of a Promise */
export type AwaitedLike<T> = T // TODO: use conditional + infer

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
  // TODO: switch + assertNever
  throw new Error('TODO: area')
}
