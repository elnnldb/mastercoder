/// Lab 17-03 — WebView/XSS hygiene
///
/// **WHY:** JS-enabled WebViews navigating to attacker hosts = session theft.
/// Allowlist hosts; strip `<script>` from injected HTML.
///
/// **WORKED EXAMPLE:** help.example ok when js off; evil denied; script tags removed.
///
/// **HARD MODE:** Blank allow/xssHygiene; recreate strip + host gate blind.
bool allowWebViewNavigation(
  Uri uri, {
  required Set<String> allowedHosts,
  required bool jsEnabled,
}) {
  if (!allowedHosts.contains(uri.host)) return false;
  // jsEnabled reserved for stricter policies; host allowlist is mandatory.
  return true;
}

String xssHygiene(String html) {
  return html.replaceAll(RegExp(r'<script\b[^>]*>[\s\S]*?</script>', caseSensitive: false), '');
}
