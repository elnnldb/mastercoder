/**
 * Lab 10-02 — Observer + Command (undoable)
 */

type Listener<T> = (value: T) => void

export class Observable<T> {
  private listeners = new Set<Listener<T>>()
  constructor(private value: T) {}

  get(): T {
    return this.value
  }

  set(value: T): void {
    this.value = value
    for (const fn of this.listeners) fn(value)
  }

  subscribe(fn: Listener<T>): () => void {
    this.listeners.add(fn)
    return () => {
      this.listeners.delete(fn)
    }
  }
}

export interface Command {
  execute(): void
  undo(): void
}

export class CommandStack {
  private undoStack: Command[] = []
  private redoStack: Command[] = []

  run(cmd: Command): void {
    // New branch invalidates redo history (standard undo UX).
    cmd.execute()
    this.undoStack.push(cmd)
    this.redoStack = []
  }

  undo(): void {
    const cmd = this.undoStack.pop()
    if (!cmd) return
    cmd.undo()
    this.redoStack.push(cmd)
  }

  redo(): void {
    const cmd = this.redoStack.pop()
    if (!cmd) return
    cmd.execute()
    this.undoStack.push(cmd)
  }
}

/** Command that sets observable to a new value (stores previous for undo) */
export function setValueCommand<T>(obs: Observable<T>, next: T): Command {
  // Capture previous at execute-time so chained undos restore correctly.
  let prev!: T
  return {
    execute() {
      prev = obs.get()
      obs.set(next)
    },
    undo() {
      obs.set(prev)
    }
  }
}
