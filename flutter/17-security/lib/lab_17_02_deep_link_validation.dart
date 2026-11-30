/// Lab 17-02 — deep link validation
///
/// **WHY:** Allowing any path on your host enables open redirects
/// (`/redirect?next=evil`). Host + path prefix allowlists close the hole.
///
/// **WORKED EXAMPLE:** /items/1 ok; /redirect?next=… denied.
///
/// **HARD MODE:** Blank isAllowedDeepLink; enforce both checks blind.
bool isAllowedDeepLink(
  Uri uri, {
  required Set<String> hosts,
  required Set<String> pathPrefixes,
}) {
  if (!hosts.contains(uri.host)) return false;
  return pathPrefixes.any((p) => uri.path == p || uri.path.startsWith('$p/'));
}
