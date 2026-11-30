import 'package:test/test.dart';
import 'package:m17_security/lab_17_03_no_log_secrets.dart';

void main() {
  test('redactSecrets', () {
    expect(
      redactSecrets({'user': 'a', 'password': 'secret'}),
      {'user': 'a', 'password': '***'},
    );
  });

  test('safeLogLine', () {
    expect(
      safeLogLine({'user': 'a', 'token': 't'}),
      contains('token=***'),
    );
    expect(safeLogLine({'user': 'a', 'token': 't'}), contains('user=a'));
  });
}
