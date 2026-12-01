# 00 — JS Core (expert floor)

If you cannot predict output without running code, you do not own the language. React sits on this.

## Mental model

```
Source → Parse → Scope binding → Execution contexts → Heap objects
```

Every value is either a **primitive** or an **object**. Functions are objects. Closures are living scopes, not copies of values.

## 1. Scope & closures

- Lexical scope is fixed at write time; dynamic binding (`this`) is not.
- A closure retains the **environment**, so mutations to closed-over bindings are visible to all closures of that environment.
- Classic trap: `var` + loop + async callback → one binding. `let` creates a binding per iteration.

**Expert habit:** draw the environment chain before debugging “wrong value later.”

## 2. `this`

Binding rules (priority):

1. `new` → new object
2. Explicit: `call` / `apply` / `bind`
3. Method call: receiver is the object before the dot
4. Default: `undefined` (strict) / global (sloppy)

Arrow functions have **no** `this`; they capture lexical `this`.

## 3. Prototypes

`obj.x` walks: own properties → `[[Prototype]]` chain → `null`.

`class` is syntax sugar over constructor + prototype. Know:

- own vs inherited
- `Object.create(proto)`
- why mutating `Array.prototype` is nuclear

## 4. Coercion & equality

- `==` coerces; `===` does not (except `NaN` / `-0` quirks — use `Object.is` when those matter).
- Truthiness ≠ Boolean: `Boolean("0") === true`, `Boolean([]) === true`.
- Prefer explicit conversion: `Number(x)`, `String(x)`, `Boolean(x)`.

## 5. Iterators & generators

Anything with `[Symbol.iterator]()` is iterable. Generators pause/resume with `.next()`, enabling lazy pipelines and cooperative async (`async function*`).

## 6. Proxy & Reflect

Proxy intercepts fundamental operations (get/set/apply/…). Reflect mirrors those ops as functions — use Reflect inside traps to preserve invariants.

Use cases at expert level: observability, validation wrappers, immutable facades — not everyday UI glue.


## Diagram

```text
scope chain:  local → outer → ... → global
  closures keep env alive
  this: new > bind/call > method > default
  proto: obj → [[Prototype]] → ... → null
```

## Lab protocol

Implement the `TODO` bodies in each lab file under `00-js-core/labs/`. Tests define the contract. Do not change tests unless a test is wrong (flag it).

```bash
npm run lab -- 00-01
```

## Checkpoint questions (answer aloud)

1. Why does a nested function see outer `let` after the outer function returned?
2. When does `obj.method()` lose `this` if passed as a callback?
3. What does `Object.create(null)` buy you?
4. Why is `[] == false` true but `[]` truthy?

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
