/**
 * Lab 06-03 — React Compiler / memo judgment (no magic)
 *
 * React Compiler can auto-memoize many cases. Experts still know when
 * manual memo / restructuring is required.
 */

export type RenderHint =
  | 'compiler-likely-handles'
  | 'stabilize-props'
  | 'split-context'
  | 'virtualize-list'
  | 'move-work-off-main'

export type Scenario = {
  id: string
  /** expensive child? */
  expensiveChild: boolean
  /** parent re-renders often? */
  chattyParent: boolean
  /** props are new object/fn every render? */
  unstableProps: boolean
  /** context value is huge + changes often? */
  fatContext: boolean
  /** list length */
  listSize: number
  /** sync CPU ms on main thread per keystroke */
  mainThreadMs: number
}

/**
 * Pick the PRIMARY fix (one). Priority if several apply:
 * 1. mainThreadMs >= 50 → move-work-off-main
 * 2. listSize >= 1000 → virtualize-list
 * 3. fatContext → split-context
 * 4. expensiveChild && chattyParent && unstableProps → stabilize-props
 * 5. expensiveChild && chattyParent → compiler-likely-handles
 * 6. else → compiler-likely-handles
 */
export function primaryFix(s: Scenario): RenderHint {
  // Ordered by impact — don't memo when the real fix is off-main or virtualize.
  if (s.mainThreadMs >= 50) return 'move-work-off-main'
  if (s.listSize >= 1000) return 'virtualize-list'
  if (s.fatContext) return 'split-context'
  if (s.expensiveChild && s.chattyParent && s.unstableProps) return 'stabilize-props'
  return 'compiler-likely-handles'
}
