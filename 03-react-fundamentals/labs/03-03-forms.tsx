/**
 * Lab 03-03 — controlled form with validation
 */
import { useState } from 'react'

export type LoginValues = { email: string; password: string }

/**
 * Controlled form. Disable submit until email contains @ and password length >= 8.
 * onSubmit called with values; prevent default.
 */
export function LoginForm({ onSubmit }: { onSubmit: (v: LoginValues) => void }) {
  // TODO
  return (
    <form>
      <input aria-label="email" />
      <input aria-label="password" type="password" />
      <button type="submit">Sign in</button>
    </form>
  )
}
