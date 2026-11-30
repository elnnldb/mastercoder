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
    // TODO: update + notify
    throw new Error('TODO: Observable.set')
  }

  subscribe(fn: Listener<T>): () => void {
    // TODO: add + return unsubscribe
    throw new Error('TODO: Observable.subscribe')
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
    // TODO: execute, push undo, clear redo
    throw new Error('TODO: run')
  }

  undo(): void {
    // TODO
    throw new Error('TODO: undo')
  }

  redo(): void {
    // TODO
    throw new Error('TODO: redo')
  }
}

/** Command that sets observable to a new value (stores previous for undo) */
export function setValueCommand<T>(obs: Observable<T>, next: T): Command {
  // TODO
  throw new Error('TODO: setValueCommand')
}
