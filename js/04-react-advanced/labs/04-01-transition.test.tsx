import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { SearchBigList } from './04-01-transition'

describe('04-01 transition', () => {
  it('keeps input controlled and filters', async () => {
    const user = userEvent.setup()
    const items = ['Apple', 'Apricot', 'Banana', 'Blueberry']
    render(<SearchBigList items={items} />)
    const input = screen.getByLabelText('search')
    await user.type(input, 'ap')
    expect(input).toHaveValue('ap')
    expect(screen.getAllByRole('listitem').map((li) => li.textContent)).toEqual([
      'Apple',
      'Apricot'
    ])
  })
})
