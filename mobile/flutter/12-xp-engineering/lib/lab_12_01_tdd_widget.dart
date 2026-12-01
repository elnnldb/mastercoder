/// Lab 12-01 — TDD widget
///
/// **WHY:** Badge formatting bugs ship as “99+” wrong cutoffs. TDD locks the
/// pure label function before the widget paints it.
///
/// **WORKED EXAMPLE:** 0→`''`, 3→`3`, 99→`99`, 100→`99+`.
///
/// **HARD MODE:** Blank badgeLabel; rediscover thresholds blind.
String badgeLabel(int count) {
  if (count <= 0) return '';
  if (count > 99) return '99+';
  return '$count';
}
