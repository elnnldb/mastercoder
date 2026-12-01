import { describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { Dialog } from './08-02-dialog'

describe('08-02 dialog', () => {
  it('a11y roles, labelledby, focus, escape', async () => {
    const user = userEvent.setup()
    const onClose = vi.fn()
    render(
      <Dialog open title="Confirm" onClose={onClose}>
        Body
      </Dialog>
    )
    const dialog = screen.getByRole('dialog')
    expect(dialog).toHaveAttribute('aria-modal', 'true')
    const heading = screen.getByRole('heading', { name: 'Confirm' })
    expect(dialog.getAttribute('aria-labelledby')).toBe(heading.id)
    expect(heading.id.length).toBeGreaterThan(0)
    expect(screen.getByRole('button', { name: 'Close' })).toHaveFocus()
    await user.keyboard('{Escape}')
    expect(onClose).toHaveBeenCalled()
  })
})
