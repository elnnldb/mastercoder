import 'package:test/test.dart';
import 'package:m09_state_architecture/lab_09_03_machine_state.dart';
void main() {
  test('09-03', () {
    expect(transition(AuthUnknown(), 'restore_ok:u1'), isA<AuthAuthenticated>());
    expect((transition(AuthUnknown(), 'restore_ok:u1') as AuthAuthenticated).userId, 'u1');
    expect(transition(AuthAuthenticated('u1'), 'sign_out'), isA<AuthSignedOut>());
    expect(transition(AuthSignedOut(), 'sign_in:u2'), isA<AuthAuthenticated>());
  });
}
