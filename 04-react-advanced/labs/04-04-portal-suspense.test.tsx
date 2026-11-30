import { describe, expect, it } from 'vitest'
import { act, render, screen, waitFor } from '@testing-library/react'
import { BodyPortal, TextGate } from './04-04-portal-suspense'

describe('04-04 portal + suspense', () => {
  it('BodyPortal mounts into document.body', () => {
    render(
      <div data-testid="app">
        <BodyPortal>
          <span>ported</span>
        </BodyPortal>
      </div>
    )
    const host = screen.getByTestId('portal-host')
    expect(host.parentElement).toBe(document.body)
    expect(host).toHaveTextContent('ported')
    expect(screen.getByTestId('app')).not.toHaveTextContent('ported')
  })

  it('TextGate shows fallback then content', async () => {
    let resolve!: (v: string) => void
    const promise = new Promise<string>((r) => {
      resolve = r
    })
    // React 19: suspending render must be inside awaited act or the boundary never wakes.
    await act(async () => {
      render(<TextGate promise={promise} fallback={<div>loading-suspense</div>} />)
    })
    expect(screen.getByText('loading-suspense')).toBeInTheDocument()
    resolve('hello-suspense')
    await waitFor(() => expect(screen.getByText('hello-suspense')).toBeInTheDocument())
  })
})
