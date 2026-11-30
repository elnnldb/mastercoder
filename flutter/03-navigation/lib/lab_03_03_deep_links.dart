/// Lab 03-03 — deep link parse + display
///
/// **WHY:** Open redirects / host spoofing via deep links are real incident
/// classes. Allowlisting hosts before navigating is non-negotiable.
///
/// **WORKED EXAMPLE:** `https://app.example/items/42?ref=x` → path `/items/42`,
/// query ref=x. Evil host → null / screen shows `invalid`.
///
/// **HARD MODE:** Blank parse + screen; enforce allowlist blind in 48h.
import 'package:flutter/material.dart';

class DeepLink {
  const DeepLink({required this.path, this.query = const {}});
  final String path;
  final Map<String, String> query;
}

DeepLink? parseDeepLink(Uri uri, {required Set<String> allowedHosts}) {
  if (!allowedHosts.contains(uri.host)) return null;
  return DeepLink(path: uri.path, query: uri.queryParameters);
}

/// Shows parsed path or 'invalid'.
class DeepLinkScreen extends StatelessWidget {
  const DeepLinkScreen({super.key, required this.uri, required this.allowedHosts});
  final Uri uri;
  final Set<String> allowedHosts;

  @override
  Widget build(BuildContext context) {
    final link = parseDeepLink(uri, allowedHosts: allowedHosts);
    return Scaffold(
      body: Text(link?.path ?? 'invalid'),
    );
  }
}
