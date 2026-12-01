import 'package:test/test.dart';
import 'package:m17_security/lab_17_01_secure_storage.dart';
void main() {
  test('17-01', () {
    expect(chooseStorage(isSecret: true, needSurviveRestart: true), StorageKind.secure);
    expect(chooseStorage(isSecret: false, needSurviveRestart: true), StorageKind.prefs);
    expect(chooseStorage(isSecret: false, needSurviveRestart: false), StorageKind.memory);
    expect(mayLog('refresh_token'), isFalse);
    expect(mayLog('theme'), isTrue);
  });
}
