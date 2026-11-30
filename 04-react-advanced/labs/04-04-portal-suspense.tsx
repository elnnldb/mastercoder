/**
 * Lab 04-04 — Portal + Suspense
 *
 * Portals escape the DOM hierarchy (modals/toasts). Suspense + `use` let
 * async data suspend rendering until the promise resolves.
 */
import { Suspense, use, useEffect, useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'

/**
 * Render children into document.body via createPortal.
 * The portal host element must have data-testid="portal-host".
 */
export function BodyPortal({ children }: { children: ReactNode }): ReactNode {
  const [host] = useState(() => {
    const el = document.createElement('div')
    el.setAttribute('data-testid', 'portal-host')
    document.body.appendChild(el)
    return el
  })

  useEffect(() => {
    return () => {
      host.remove()
    }
  }, [host])

  return createPortal(children, host)
}

/**
 * Suspend until `promise` resolves, then render <p>{text}</p>.
 * Use React `use(promise)`.
 */
export function SuspendedText({ promise }: { promise: Promise<string> }): ReactNode {
  const text = use(promise)
  return <p>{text}</p>
}

/** Suspense boundary with fallback around SuspendedText */
export function TextGate({
  promise,
  fallback
}: {
  promise: Promise<string>
  fallback: ReactNode
}): ReactNode {
  return (
    <Suspense fallback={fallback}>
      <SuspendedText promise={promise} />
    </Suspense>
  )
}

export { Suspense, use, createPortal }
