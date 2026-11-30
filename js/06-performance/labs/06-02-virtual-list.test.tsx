import { describe, expect, it } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { VirtualList } from './06-02-virtual-list'

describe('06-02 virtual list', () => {
  it('renders only a window of rows', () => {
    const items = Array.from({ length: 1000 }, (_, i) => `row-${i}`)
    render(<VirtualList items={items} rowHeight={20} height={100} overscan={1} />)
    const lis = screen.getAllByRole('listitem')
    // viewport 100/20 = 5 visible + overscan*2 ≈ <= 5+2+2 = 9, allow some slack
    expect(lis.length).toBeLessThan(20)
    expect(lis.length).toBeGreaterThan(4)
    expect(screen.getByText('row-0')).toBeInTheDocument()
  })

  it('updates window on scroll', () => {
    const items = Array.from({ length: 1000 }, (_, i) => `row-${i}`)
    render(<VirtualList items={items} rowHeight={20} height={100} overscan={1} />)
    fireEvent.scroll(screen.getByTestId('viewport'), { target: { scrollTop: 400 } })
    expect(screen.getByText('row-20')).toBeInTheDocument()
    expect(screen.queryByText('row-0')).toBeNull()
  })
})
