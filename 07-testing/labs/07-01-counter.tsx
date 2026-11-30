/**
 * Lab 07-01 — simple interactive widget for RTL practice
 * Implement the component; tests already describe behavior.
 */
import { useState } from 'react'

export function Counter({ initial = 0 }: { initial?: number }) {
  // TODO: increment / decrement / reset; decrement must not go below 0
  return (
    <div>
      <output aria-live="polite">{initial}</output>
      <button type="button">+</button>
      <button type="button">-</button>
      <button type="button">reset</button>
    </div>
  )
}
