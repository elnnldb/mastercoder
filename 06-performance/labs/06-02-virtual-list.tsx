/**
 * Lab 06-02 — tiny fixed-row virtual list
 *
 * Only mount rows visible in the viewport (+ overscan).
 * rowHeight is fixed. containerHeight is fixed.
 */
import { useMemo, useState, type UIEvent } from 'react'

export function VirtualList({
  items,
  rowHeight,
  height,
  overscan = 2
}: {
  items: string[]
  rowHeight: number
  height: number
  overscan?: number
}) {
  const [scrollTop, setScrollTop] = useState(0)

  // TODO: compute start/end indices, total height, offset translate
  const start = 0
  const end = items.length
  const slice = items.slice(start, end)

  return (
    <div
      data-testid="viewport"
      style={{ height, overflow: 'auto', position: 'relative' }}
      onScroll={(e: UIEvent<HTMLDivElement>) => setScrollTop(e.currentTarget.scrollTop)}
    >
      <div style={{ height: items.length * rowHeight, position: 'relative' }}>
        <ul style={{ position: 'absolute', top: start * rowHeight, margin: 0, padding: 0 }}>
          {slice.map((item, i) => (
            <li key={start + i} style={{ height: rowHeight, listStyle: 'none' }}>
              {item}
            </li>
          ))}
        </ul>
      </div>
    </div>
  )
}
