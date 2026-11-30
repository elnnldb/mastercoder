/**
 * Lab 04-04 — Portal + Suspense
 */
import { Suspense, use, type ReactNode } from 'react'
import { createPortal } from 'react-dom'

/**
 * Render children into document.body via createPortal.
 * The portal host element must have data-testid="portal-host".
 */
export function BodyPortal({ children }: { children: ReactNode }): ReactNode {
  // TODO
  throw new Error('TODO: BodyPortal')
}

/**
 * Suspend until `promise` resolves, then render <p>{text}</p>.
 * Use React `use(promise)`.
 */
export function SuspendedText({ promise }: { promise: Promise<string> }): ReactNode {
  // TODO
  throw new Error('TODO: SuspendedText')
}

/** Suspense boundary with fallback around SuspendedText */
export function TextGate({
  promise,
  fallback
}: {
  promise: Promise<string>
  fallback: ReactNode
}): ReactNode {
  // TODO
  throw new Error('TODO: TextGate')
}

export { Suspense, use, createPortal }
