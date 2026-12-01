# JavaScript / TypeScript / React — Standards & References

Authoritative specs and conventions for this track. Prefer primary sources over blog posts.

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00–02 Language & types | [ECMA-262](https://tc39.es/ecma262/) ECMAScript Language Specification; [TypeScript Handbook](https://www.typescriptlang.org/docs/handbook/) | Runtime semantics, Promise jobs, iterators; TS is a typed superset (not an ECMA standard) |
| 01 Async / event loop | ECMA-262 § Jobs and Host Hooks; [HTML Living Standard — event loops](https://html.spec.whatwg.org/multipage/webappapis.html#event-loops) | Microtasks vs tasks; Node uses libuv + its own nextTick rules |
| 03–08 React | [React docs](https://react.dev/); [WHATWG DOM](https://dom.spec.whatwg.org/) | Render model is framework; DOM/events are WHATWG |
| 14 WASM | [WebAssembly Core Spec](https://webassembly.github.io/spec/core/); [JS API](https://webassembly.github.io/spec/js-api/) | Binary format + host bindings |
| 17 Security | [W3C CSP Level 3](https://www.w3.org/TR/CSP3/); [OWASP Cheat Sheet Series](https://cheatsheetseries.owasp.org/) | Defense-in-depth; not a language RFC |
| 18 npm delivery | [npm package.json](https://docs.npmjs.com/cli/v10/configuring-npm/package-json); [Node.js package entry points](https://nodejs.org/api/packages.html); SemVer | `exports`, `type`, peerDeps |
| 19 Platform | [WHATWG HTML](https://html.spec.whatwg.org/); [WHATWG Fetch](https://fetch.spec.whatwg.org/); [Indexed DB](https://w3c.github.io/IndexedDB/); [ECMA-402 Intl](https://tc39.es/ecma402/); [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/) | Browser platform surface |
| HTTP / WS (when used) | [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) HTTP Semantics; [RFC 6455](https://www.rfc-editor.org/rfc/rfc6455) WebSocket | Wire protocols for Fetch / WS clients |
| Track-wide | [TC39 process](https://tc39.es/process-document/) | How language features graduate |

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript).
