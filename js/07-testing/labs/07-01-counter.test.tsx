import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { Counter } from './07-01-counter'

describe('07-01 counter', () => {
  it('increments decrements resets and clamps at 0', async () => {
    const user = userEvent.setup()
    render(<Counter initial={1} />)
    const out = screen.getByRole('status')
    expect(out).toHaveTextContent('1')
    await user.click(screen.getByRole('button', { name: '+' }))
    expect(out).toHaveTextContent('2')
    await user.click(screen.getByRole('button', { name: '-' }))
    await user.click(screen.getByRole('button', { name: '-' }))
    await user.click(screen.getByRole('button', { name: '-' }))
    expect(out).toHaveTextContent('0')
    expect(screen.getByRole('button', { name: '-' })).toBeDisabled()
    await user.click(screen.getByRole('button', { name: '+' }))
    expect(screen.getByRole('button', { name: '-' })).toBeEnabled()
    await user.click(screen.getByRole('button', { name: 'reset' }))
    expect(out).toHaveTextContent('1')
  })
})
