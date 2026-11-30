/**
 * Lab 03-03 — controlled form with validation
 *
 * Keep inputs controlled; gate submit on derived validity; always preventDefault.
 */
import { useState } from 'react'

export type LoginValues = { email: string; password: string }

/**
 * Controlled form. Disable submit until email contains @ and password length >= 8.
 * onSubmit called with values; prevent default.
 */
export function LoginForm({ onSubmit }: { onSubmit: (v: LoginValues) => void }) {
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const valid = email.includes('@') && password.length >= 8

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        if (!valid) return
        onSubmit({ email, password })
      }}
    >
      <input
        aria-label="email"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
      />
      <input
        aria-label="password"
        type="password"
        value={password}
        onChange={(e) => setPassword(e.target.value)}
      />
      <button type="submit" disabled={!valid}>
        Sign in
      </button>
    </form>
  )
}
