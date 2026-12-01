# 08 — Expert Patterns

## Compound components

Share implicit state via context so the API reads like HTML:

```tsx
<Select value={v} onChange={setV}>
  <Select.Trigger />
  <Select.List>
    <Select.Option value="a">A</Select.Option>
  </Select.List>
</Select>
```

Consumers compose; you own accessibility and keyboard.

## Headless vs styled

Headless = behavior + a11y, no visual lock-in. Your design system wraps headless primitives.

## Accessibility checklist (expert bar)

- Keyboard: Tab, Enter/Space, Escape, arrows where expected
- Focus trap in dialogs; restore focus on close
- `aria-*` that match the pattern (combobox ≠ listbox ≠ menu)
- Prefer semantic elements before ARIA

## Design system habits

- Tokens (color, space, type) as CSS variables
- Composition over prop explosion (`variant` × `size` × `color` matrices)
- Document do/don't with examples

## Capstone next

`projects/headless-select` is where this becomes real.


## Diagram

```text
module boundaries · DI · adapters
  error boundaries · retry/backoff
  feature folders over layer sprawl
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
