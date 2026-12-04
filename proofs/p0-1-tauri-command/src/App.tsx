import { useEffect, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import './App.css'

type SubmitProofResponse = {
  schemaVersion: number
  correlationId: string
  requestId: string
  accepted: boolean
  replayed: boolean
  receivedAtUnixMs: number
}

type CommandError = {
  schemaVersion: number
  code: string
  message: string
  retryable: boolean
  correlationId: string
  fieldErrors?: Record<string, string>
}

type Entry = {
  label: string
  kind: 'success' | 'error' | 'denied'
  payload: SubmitProofResponse | CommandError | string
}

let requestCounter = 0
function nextRequestId() {
  requestCounter += 1
  return `req-${Date.now()}-${requestCounter}`
}

function isTauriRuntime() {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

function App() {
  const [entries, setEntries] = useState<Entry[]>([])
  const [busy, setBusy] = useState(false)
  const [lastRequestId, setLastRequestId] = useState<string | null>(null)
  const started = useRef(false)

  function append(entry: Entry) {
    setEntries((prev) => [...prev, entry])
  }

  async function invokeValid(requestId: string, label = 'Valid request') {
    try {
      const response = await invoke<SubmitProofResponse>('submit_proof', {
        request: { requestId, patientCode: 'PAT-0042', systolic: 120, diastolic: 80 },
      })
      append({ label, kind: 'success', payload: response })
    } catch (error) {
      append({ label, kind: 'error', payload: (error ?? 'Unknown error') as CommandError })
    }
  }

  async function invokeInvalid(requestId: string) {
    try {
      const response = await invoke<SubmitProofResponse>('submit_proof', {
        request: { requestId, patientCode: 'bad code', systolic: 80, diastolic: 90 },
      })
      append({ label: 'Invalid request', kind: 'success', payload: response })
    } catch (error) {
      append({ label: 'Invalid request', kind: 'error', payload: (error ?? 'Unknown error') as CommandError })
    }
  }

  async function invokeReplay(requestId: string) {
    try {
      const response = await invoke<SubmitProofResponse>('submit_proof', {
        request: { requestId, patientCode: 'PAT-0042', systolic: 120, diastolic: 80 },
      })
      append({ label: 'Replay same request id', kind: 'success', payload: response })
    } catch (error) {
      append({ label: 'Replay same request id', kind: 'error', payload: (error ?? 'Unknown error') as CommandError })
    }
  }

  async function probeDenied() {
    try {
      await invoke('plugin:window|set_title', { label: 'main', value: 'should-not-apply' })
      append({
        label: 'Capability probe (ungranted command)',
        kind: 'denied',
        payload: 'UNEXPECTED: command was allowed. Capability default is broader than expected.',
      })
    } catch (error) {
      append({ label: 'Capability probe (ungranted command)', kind: 'denied', payload: String(error) })
    }
  }

  async function runAll() {
    setBusy(true)
    setEntries([])
    try {
      const validId = nextRequestId()
      setLastRequestId(validId)
      await invokeValid(validId)
      await invokeInvalid(nextRequestId())
      await invokeReplay(validId)
      await probeDenied()
    } finally {
      setBusy(false)
    }
  }

  useEffect(() => {
    if (!isTauriRuntime() || started.current) return
    started.current = true
    void runAll()
  }, [])

  return (
    <main className="proof">
      <header>
        <p className="eyebrow">Phase 0 · P0-1</p>
        <h1>Typed Tauri command proof</h1>
        <p className="subtitle">
          UI → Tauri invoke → typed Rust DTO. Cases run automatically on launch; buttons rerun
          each check individually.
        </p>
        <p className={isTauriRuntime() ? 'runtime ok' : 'runtime warn'}>
          Runtime: {isTauriRuntime() ? 'Tauri (native window)' : 'browser only (invoke will fail)'}
        </p>
      </header>

      <section className="actions">
        <button type="button" onClick={runAll} disabled={busy}>
          Run all cases
        </button>
        <button
          type="button"
          onClick={() => {
            const id = nextRequestId()
            setLastRequestId(id)
            void invokeValid(id)
          }}
          disabled={busy}
        >
          Valid request
        </button>
        <button type="button" onClick={() => void invokeInvalid(nextRequestId())} disabled={busy}>
          Invalid request
        </button>
        <button
          type="button"
          onClick={() => {
            if (!lastRequestId) {
              append({ label: 'Replay', kind: 'error', payload: 'Run a valid request first.' })
              return
            }
            void invokeReplay(lastRequestId)
          }}
          disabled={busy}
        >
          Replay
        </button>
      </section>

      <section className="log">
        {entries.length === 0 && <p className="empty">Running proof cases…</p>}
        {entries.map((entry, index) => {
          const errorPayload =
            entry.kind === 'error' && typeof entry.payload === 'object'
              ? (entry.payload as CommandError)
              : null
          const successPayload =
            entry.kind === 'success' ? (entry.payload as SubmitProofResponse) : null

          return (
            <article key={index} className={`result ${entry.kind}`}>
              <div className="result-head">
                <strong>{entry.label}</strong>
                {errorPayload && (
                  <span className="corr">correlationId: {errorPayload.correlationId}</span>
                )}
                {successPayload && (
                  <span className="corr">correlationId: {successPayload.correlationId}</span>
                )}
              </div>

              {errorPayload && (
                <div className="safe-error">
                  <p>
                    <b>{errorPayload.code}</b> — {errorPayload.message}
                  </p>
                  <p>retryable: {String(errorPayload.retryable)}</p>
                  {errorPayload.fieldErrors && (
                    <ul>
                      {Object.entries(errorPayload.fieldErrors).map(([field, message]) => (
                        <li key={field}>
                          <code>{field}</code>: {message}
                        </li>
                      ))}
                    </ul>
                  )}
                </div>
              )}

              <pre>{JSON.stringify(entry.payload, null, 2)}</pre>
            </article>
          )
        })}
      </section>
    </main>
  )
}

export default App
