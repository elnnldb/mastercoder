import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import {
  ExpensiveChild,
  Parent,
  resetExpensiveRenderCount,
  expensiveRenderCount
} from './06-01-memo'

describe('06-01 memo', () => {
  it('Parent tick does not re-render ExpensiveChild', async () => {
    const user = userEvent.setup()
    resetExpensiveRenderCount()
    render(<Parent />)
    expect(expensiveRenderCount).toBe(1)
    await user.click(screen.getByRole('button', { name: /tick/ }))
    expect(expensiveRenderCount).toBe(1)
  })

  it('ExpensiveChild still memoizes when props equal', () => {
    resetExpensiveRenderCount()
    const nop = () => {}
    const { rerender } = render(<ExpensiveChild label="x" onPing={nop} />)
    rerender(<ExpensiveChild label="x" onPing={nop} />)
    expect(expensiveRenderCount).toBe(1)
  })
})
