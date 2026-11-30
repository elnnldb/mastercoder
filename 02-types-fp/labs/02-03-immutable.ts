/**
 * Lab 02-03 — immutable updates (no lodash, no immer)
 *
 * Copy only the path that changed; reuse unchanged references (structural sharing).
 */

export type User = { id: string; name: string; tags: string[] }
export type State = { users: User[]; selectedId: string | null }

/** Return new state with user name updated; original untouched. */
export function renameUser(state: State, id: string, name: string): State {
  return {
    ...state,
    // Untouched users keep the same object identity.
    users: state.users.map((u) => (u.id === id ? { ...u, name } : u))
  }
}

/** Add tag if missing; no-op if present. Never mutate. */
export function addTag(state: State, id: string, tag: string): State {
  return {
    ...state,
    users: state.users.map((u) => {
      if (u.id !== id) return u
      if (u.tags.includes(tag)) return u
      return { ...u, tags: [...u.tags, tag] }
    })
  }
}

/** Remove user by id */
export function removeUser(state: State, id: string): State {
  return {
    ...state,
    users: state.users.filter((u) => u.id !== id)
  }
}
