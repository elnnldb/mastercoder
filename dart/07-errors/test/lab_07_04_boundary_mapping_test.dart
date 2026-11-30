import 'package:test/test.dart';
import 'package:m07_errors/lab_07_04_boundary_mapping.dart';

void main() {
  test('toApi mapping', () {
    expect(toApi(DomainError('not_found')).status, 404);
    expect(toApi(DomainError('conflict')).status, 409);
    expect(toApi(DomainError('weird')).status, 500);
  });
}
