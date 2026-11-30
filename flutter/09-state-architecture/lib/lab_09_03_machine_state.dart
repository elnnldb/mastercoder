/// Lab 09-03 — machine-ish state
///
/// **WHY:** Bool soup (`isLoading && user != null`) hides illegal states.
/// Sealed AuthState + explicit transitions make illegal combos unrepresentable.
///
/// **WORKED EXAMPLE:** Unknown + `restore_ok:u1` → Authenticated(u1);
/// Authenticated + `sign_out` → SignedOut; SignedOut + `sign_in:u2` → Auth(u2).
///
/// **HARD MODE:** Blank transition; cover every event without wildcards blind.
sealed class AuthState {}

class AuthUnknown extends AuthState {}

class AuthAuthenticated extends AuthState {
  AuthAuthenticated(this.userId);
  final String userId;
}

class AuthSignedOut extends AuthState {}

AuthState transition(AuthState current, String event) {
  if (event.startsWith('restore_ok:')) {
    return AuthAuthenticated(event.substring('restore_ok:'.length));
  }
  if (event.startsWith('sign_in:')) {
    return AuthAuthenticated(event.substring('sign_in:'.length));
  }
  if (event == 'sign_out') {
    return AuthSignedOut();
  }
  return current;
}
