from lab_14_01_pairing_rotation import pairs_for_round, unique_partners


def test_pairs():
    people = ["a", "b", "c", "d"]
    p0 = pairs_for_round(people, 0)
    assert len(p0) == 2
    flat = {x for pair in p0 for x in pair}
    assert flat == set(people)


def test_spread():
    people = ["a", "b", "c", "d"]
    seen = unique_partners(people, 3)
    assert len(seen["a"]) >= 2
