from lab_07_01_semver_compat import Schema, is_backward_compatible, bump_kind


def test_add_optional_minor():
    old = Schema(frozenset({"id"}), frozenset())
    new = Schema(frozenset({"id"}), frozenset({"nick"}))
    assert is_backward_compatible(old, new)
    assert bump_kind(old, new) == "minor"


def test_remove_field_major():
    old = Schema(frozenset({"id", "name"}), frozenset())
    new = Schema(frozenset({"id"}), frozenset())
    assert not is_backward_compatible(old, new)
    assert bump_kind(old, new) == "major"
