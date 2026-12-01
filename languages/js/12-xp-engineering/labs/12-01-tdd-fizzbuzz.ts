/**
 * Lab 12-01 — TDD kata
 *
 * Practice: make ONE test pass at a time (see test file order).
 * Rules: n % 15 FizzBuzz, % 3 Fizz, % 5 Buzz, else String(n)
 * Range: fizzbuzzRange(from, to) inclusive.
 */

export function fizzbuzz(n: number): string {
  // Check 15 first so multiples of both 3 and 5 are not swallowed by the 3/5 cases.
  if (n % 15 === 0) return 'FizzBuzz'
  if (n % 3 === 0) return 'Fizz'
  if (n % 5 === 0) return 'Buzz'
  return String(n)
}

export function fizzbuzzRange(from: number, to: number): string[] {
  // Inclusive range keeps the kata aligned with classic TDD examples.
  const out: string[] = []
  for (let n = from; n <= to; n++) out.push(fizzbuzz(n))
  return out
}
