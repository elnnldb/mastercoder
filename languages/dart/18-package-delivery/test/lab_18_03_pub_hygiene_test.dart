import 'package:test/test.dart';
import 'package:m18_package_delivery/lab_18_03_pub_hygiene.dart';

void main() {
  test('ready package', () {
    final p = PubHygiene(
      description: 'A toolkit',
      repository: 'https://github.com/ex/x',
      topics: ['utils'],
    );
    expect(p.isReady, isTrue);
    expect(p.problems(), isEmpty);
  });

  test('problems listed', () {
    final p = PubHygiene(publishToNone: true, description: '');
    expect(p.isReady, isFalse);
    expect(p.problems(), isNotEmpty);
  });
}
