/**
 * Lab 02-03 — immutable updates (no lodash, no immer)
 */

export type User = { id: string; name: string; tags: string[] }
export type State = { users: User[]; selectedId: string | null }

/** Return new state with user name updated; original untouched. */
export function renameUser(state: State, id: string, name: string): State {
  // TODO
  throw new Error('TODO: renameUser')
}

/** Add tag if missing; no-op if present. Never mutate. */
export function addTag(state: State, id: string, tag: string): State {
  // TODO
  throw new Error('TODO: addTag')
}

/** Remove user by id */
export function removeUser(state: State, id: string): State {
  // TODO
  throw new Error('TODO: removeUser')
}
