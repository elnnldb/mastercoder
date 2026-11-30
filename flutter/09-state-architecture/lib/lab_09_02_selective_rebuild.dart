/// Lab 09-02 — selective rebuild
///
/// **WHY:** Global “store changed” rebuilds the world. Slice listeners keep
/// cart badge updates from rebuilding the profile header.
///
/// **WORKED EXAMPLE:** changedSlice `cart` → `{badge, cartPage}`.
///
/// **HARD MODE:** Blank whoRebuilds; derive from map alone blind.
Set<String> whoRebuilds({
  required Map<String, Set<String>> listenersBySlice,
  required String changedSlice,
}) =>
    {...?listenersBySlice[changedSlice]};
