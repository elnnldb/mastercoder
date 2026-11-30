/**
 * Lab 07-01 — interactive counter (RTL practice)
 *
 * - Show count in <output role="status" aria-live="polite">
 * - Buttons: +, -, reset (accessible names)
 * - Decrement disabled at 0; never go below 0
 * - Reset restores `initial`
 */
import { useState } from 'react'

export function Counter({ initial = 0 }: { initial?: number }) {
  // TODO
  return (
    <div>
      <output aria-live="polite">{initial}</output>
      <button type="button">+</button>
      <button type="button">-</button>
      <button type="button">reset</button>
    </div>
  )
}
