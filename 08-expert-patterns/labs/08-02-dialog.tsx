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
  // TODO: useId for title, useRef+useEffect for focus, keydown Escape
  void useEffect
  void useId
  void useRef
  if (!open) return null
  return (
    <div>
      <h2>{title}</h2>
      {children}
      <button type="button" onClick={onClose}>
        Close
      </button>
    </div>
  )
}
