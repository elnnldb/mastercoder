/// Lab 17-01 — secure storage
///
/// **WHY:** Refresh tokens in SharedPreferences are stolen on rooted devices /
/// backups. Secrets → secure; durable prefs → prefs; ephemeral → memory.
///
/// **WORKED EXAMPLE:** secret+survive→secure; theme mayLog true; refresh_token false.
///
/// **HARD MODE:** Blank chooseStorage/mayLog; re-encode policy blind.
enum StorageKind { secure, prefs, memory }

StorageKind chooseStorage({required bool isSecret, required bool needSurviveRestart}) {
  if (isSecret) return StorageKind.secure;
  if (needSurviveRestart) return StorageKind.prefs;
  return StorageKind.memory;
}

bool mayLog(String key) {
  final sensitive = {'refresh_token', 'access_token', 'password', 'secret'};
  return !sensitive.contains(key);
}
