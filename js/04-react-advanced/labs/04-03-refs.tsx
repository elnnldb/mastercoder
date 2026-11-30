/**
 * Lab 04-03 — refs & imperative handle
 *
 * Expose a narrow imperative API to parents without leaking the DOM node
 * unless you intend to.
 */
import { forwardRef, useImperativeHandle, useRef } from 'react'

export type FocusHandle = { focus: () => void }

/**
 * TextField exposes focus() to parent via ref.
 */
export const TextField = forwardRef<FocusHandle, { label: string }>(function TextField(
  { label },
  ref
) {
  const inputRef = useRef<HTMLInputElement>(null)
  useImperativeHandle(ref, () => ({
    focus: () => {
      inputRef.current?.focus()
    }
  }))
  return <input ref={inputRef} aria-label={label} />
})

export function FocusDemo() {
  const ref = useRef<FocusHandle>(null)
  return (
    <div>
      <TextField ref={ref} label="name" />
      <button type="button" onClick={() => ref.current?.focus()}>
        focus
      </button>
    </div>
  )
}
