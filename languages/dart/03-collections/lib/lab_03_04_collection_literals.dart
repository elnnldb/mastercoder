/// Lab 03-04 — collection-if/for/spread
///
/// **WHY:** Collection-if/for/spread build lists and maps without temporary
/// buffers or nested if/add noise. Conditional API payloads and Flutter
/// children lists use the same syntax — get it right once.
///
/// **WORKED EXAMPLE:** `buildList(includeZero: true, extra: [9], n: 2)` →
/// `[0, 9, 1, 4]`; `buildMap(kind: 'user', admin: true, extra: {'id': 1})` →
/// `{kind: user, role: admin, id: 1}`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// Build a list using collection-if / for / spread.
/// Include 0 if [includeZero]; then spread [extra]; then for i in 1..[n] add i*i.
List<int> buildList({
  required bool includeZero,
  required List<int> extra,
  required int n,
}) {
  return [
    if (includeZero) 0,
    ...extra,
    for (var i = 1; i <= n; i++) i * i,
  ];
}

/// Build a map: always `'kind': kind`; if [admin] add `'role': 'admin'`;
/// spread [extra].
Map<String, Object?> buildMap({
  required String kind,
  required bool admin,
  required Map<String, Object?> extra,
}) {
  return {
    'kind': kind,
    if (admin) 'role': 'admin',
    ...extra,
  };
}
