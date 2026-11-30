import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { TodoFilter, TripleBump, type Todo } from './03-01-render-model'

describe('03-01 render model', () => {
  it('TripleBump adds 3 per click', async () => {
    const user = userEvent.setup()
    render(<TripleBump />)
    await user.click(screen.getByRole('button', { name: 'bump' }))
    expect(screen.getByTestId('count')).toHaveTextContent('3')
    await user.click(screen.getByRole('button', { name: 'bump' }))
    expect(screen.getByTestId('count')).toHaveTextContent('6')
  })

  it('TodoFilter derives list', async () => {
    const user = userEvent.setup()
    const todos: Todo[] = [
      { id: '1', text: 'Write tests', done: false },
      { id: '2', text: 'Ship feature', done: true },
      { id: '3', text: 'Write docs', done: false }
    ]
    render(<TodoFilter todos={todos} />)
    expect(screen.getAllByRole('listitem')).toHaveLength(3)
    await user.type(screen.getByLabelText('query'), 'Write')
    expect(screen.getAllByRole('listitem').map((li) => li.textContent)).toEqual([
      'Write tests',
      'Write docs'
    ])
    await user.click(screen.getByRole('checkbox'))
    expect(screen.getAllByRole('listitem').map((li) => li.textContent)).toEqual([
      'Write tests',
      'Write docs'
    ])
  })
})
