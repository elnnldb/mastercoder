/// Lab 13-01 — compose / pipe
///
/// **WHY:** Function composition builds pipelines without intermediate locals.
/// `compose(g,f)` is mathematical `g∘f` (right-to-left); `pipe(f,g)` reads
/// left-to-right for data flow — prefer pipe in business code for clarity.
///
/// **WORKED EXAMPLE:** `compose((n)=>'n=$n', (x)=>x+1)(1)` → `'n=2'`;
/// same result via `pipe((x)=>x+1, (n)=>'n=$n')(1)`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

typedef Fn<A, B> = B Function(A);

Fn<A, C> compose<A, B, C>(Fn<B, C> g, Fn<A, B> f) =>
    (a) => g(f(a)); // g∘f — apply f first

Fn<A, C> pipe<A, B, C>(Fn<A, B> f, Fn<B, C> g) =>
    (a) => g(f(a)); // data flows f then g (left → right)
