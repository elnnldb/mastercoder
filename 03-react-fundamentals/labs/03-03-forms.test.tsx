import { describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { LoginForm } from './03-03-forms'

describe('03-03 forms', () => {
  it('validates and submits', async () => {
    const user = userEvent.setup()
    const onSubmit = vi.fn()
    render(<LoginForm onSubmit={onSubmit} />)
    const submit = screen.getByRole('button', { name: 'Sign in' })
    expect(submit).toBeDisabled()
    await user.type(screen.getByLabelText('email'), 'a@b.co')
    await user.type(screen.getByLabelText('password'), 'password1')
    expect(submit).toBeEnabled()
    await user.click(submit)
    expect(onSubmit).toHaveBeenCalledWith({ email: 'a@b.co', password: 'password1' })
  })
})
