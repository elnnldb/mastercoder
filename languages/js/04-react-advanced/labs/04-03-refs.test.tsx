import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { FocusDemo } from './04-03-refs'

describe('04-03 refs', () => {
  it('focus button focuses the input', async () => {
    const user = userEvent.setup()
    render(<FocusDemo />)
    const input = screen.getByLabelText('name')
    expect(input).not.toHaveFocus()
    await user.click(screen.getByRole('button', { name: 'focus' }))
    expect(input).toHaveFocus()
  })
})
