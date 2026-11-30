/**
 * Lab 07-02 — async UI states
 */
import { useState } from 'react'

type Status = 'idle' | 'loading' | 'success' | 'error'

export function Joke({ load }: { load: () => Promise<string> }) {
  const [status, setStatus] = useState<Status>('idle')
  const [joke, setJoke] = useState('')
  const [error, setError] = useState('')

  async function run() {
    setStatus('loading')
    setError('')
    try {
      const text = await load()
      setJoke(text)
      setStatus('success')
    } catch (e) {
      setError(e instanceof Error ? e.message : 'failed')
      setStatus('error')
    }
  }

  if (status === 'idle') {
    return (
      <button type="button" onClick={run}>
        Load joke
      </button>
    )
  }

  if (status === 'loading') {
    return <div>Loading…</div>
  }

  if (status === 'error') {
    return (
      <div>
        <p>{error || 'error'}</p>
        <button type="button" onClick={run}>
          Retry
        </button>
      </div>
    )
  }

  return <div>{joke}</div>
}
