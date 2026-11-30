/// Lab 19-03 — mobile lifecycle/background
///
/// **WHY:** OS kills paused apps mid-upload. Checkpoint on pause; cancel UI
/// work on detached; ignore hidden noise.
///
/// **WORKED EXAMPLE:** resumed+upload→continue; paused+upload→checkpoint;
/// detached→cancel_ui; hidden→ignore.
///
/// **HARD MODE:** Blank onLifecycle; map enum → action strings blind.
enum AppLifecycle { resumed, inactive, paused, detached, hidden }

String onLifecycle(AppLifecycle state, {required bool uploadInFlight}) {
  switch (state) {
    case AppLifecycle.resumed:
      return 'continue';
    case AppLifecycle.paused:
      return uploadInFlight ? 'checkpoint' : 'ignore';
    case AppLifecycle.detached:
      return 'cancel_ui';
    case AppLifecycle.hidden:
    case AppLifecycle.inactive:
      return 'ignore';
  }
}
