import { describe, expect, it, vi } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { Joke } from './07-02-async-ui'

describe('07-02 async ui', () => {
  it('loads a joke', async () => {
    const user = userEvent.setup()
    const load = vi.fn().mockResolvedValue('Why did the chicken…')
    render(<Joke load={load} />)
    await user.click(screen.getByRole('button', { name: /load joke/i }))
    expect(screen.getByText(/loading/i)).toBeInTheDocument()
    expect(await screen.findByText(/chicken/i)).toBeInTheDocument()
  })

  it('shows error and retries', async () => {
    const user = userEvent.setup()
    const load = vi
      .fn()
      .mockRejectedValueOnce(new Error('network'))
      .mockResolvedValueOnce('Knock knock')
    render(<Joke load={load} />)
    await user.click(screen.getByRole('button', { name: /load joke/i }))
    expect(await screen.findByText(/network|error|failed/i)).toBeInTheDocument()
    await user.click(screen.getByRole('button', { name: /retry/i }))
    await waitFor(() => expect(screen.getByText(/Knock knock/i)).toBeInTheDocument())
  })
})
