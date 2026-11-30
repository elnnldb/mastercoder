import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { ThemeProvider, ThemeToggle } from './05-01-context'

describe('05-01 context', () => {
  it('toggles theme', async () => {
    const user = userEvent.setup()
    render(
      <ThemeProvider>
        <ThemeToggle />
      </ThemeProvider>
    )
    const btn = screen.getByRole('button')
    expect(btn).toHaveTextContent('light')
    await user.click(btn)
    expect(btn).toHaveTextContent('dark')
  })
})
