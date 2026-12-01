/**
 * Lab 08-02 — accessible dialog basics
 *
 * Requirements:
 * - role="dialog" aria-modal="true" aria-labelledby pointing at title id
 * - Escape closes
 * - Focus moves to close button on open
 * - onClose called when Escape or close clicked
 */
import { useEffect, useId, useRef, type ReactNode } from 'react'

export function Dialog({
  open,
  title,
  onClose,
  children
}: {
  open: boolean
  title: string
  onClose: () => void
  children: ReactNode
}) {
  const titleId = useId()
  const closeRef = useRef<HTMLButtonElement>(null)

  useEffect(() => {
    if (!open) return
    // Move focus into the dialog so keyboard users land on Close.
    closeRef.current?.focus()

    function onKeyDown(e: KeyboardEvent) {
      if (e.key === 'Escape') onClose()
    }
    document.addEventListener('keydown', onKeyDown)
    return () => document.removeEventListener('keydown', onKeyDown)
  }, [open, onClose])

  if (!open) return null

  return (
    <div role="dialog" aria-modal="true" aria-labelledby={titleId}>
      <h2 id={titleId}>{title}</h2>
      {children}
      <button type="button" ref={closeRef} onClick={onClose}>
        Close
      </button>
    </div>
  )
}
