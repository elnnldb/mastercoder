import 'package:test/test.dart';
import 'package:m18_package_delivery/lab_18_01_semver.dart';

void main() {
  test('bumpFor', () {
    expect(bumpFor(breaking: true, feature: true), Bump.major);
    expect(bumpFor(breaking: false, feature: true), Bump.minor);
    expect(bumpFor(breaking: false, feature: false), Bump.patch);
  });

  test('nextVersion', () {
    expect(nextVersion('1.2.3', Bump.major), '2.0.0');
    expect(nextVersion('1.2.3', Bump.minor), '1.3.0');
    expect(nextVersion('1.2.3', Bump.patch), '1.2.4');
  });
}
