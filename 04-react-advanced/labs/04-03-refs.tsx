/**
 * Lab 04-03 — refs & imperative handle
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
  // TODO
  return <input aria-label={label} />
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
