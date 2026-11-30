/// Lab 18-03 — pub.dev hygiene
///
/// **WHY:** pub.dev scores and humans both judge description, repo links, and whether
/// you accidentally leave `publish_to: none`. Hygiene is part of delivery — not a
/// post-publish chore.
///
/// **WORKED EXAMPLE:** description + repository → `isReady` true, empty problems.
/// `publishToNone: true` + empty description → not ready, non-empty problems.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

class PubHygiene {
  final String? homepage;
  final String? repository;
  final String? description;
  final bool publishToNone;
  final List<String> topics;

  PubHygiene({
    this.homepage,
    this.repository,
    this.description,
    this.publishToNone = false,
    this.topics = const [],
  });

  bool get _hasDescription =>
      description != null && description!.trim().isNotEmpty;

  bool get _hasLink =>
      (homepage != null && homepage!.trim().isNotEmpty) ||
      (repository != null && repository!.trim().isNotEmpty);

  /// True when ready-ish for pub.dev: description non-empty, not publish_to none,
  /// and homepage or repository set.
  bool get isReady => _hasDescription && !publishToNone && _hasLink;

  List<String> problems() {
    final issues = <String>[];
    if (!_hasDescription) issues.add('missing description');
    if (publishToNone) issues.add('publish_to: none blocks pub.dev');
    if (!_hasLink) issues.add('missing homepage or repository');
    return issues;
  }
}
