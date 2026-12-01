from lab_14_02_story_estimate import estimate, high_disagreement


def test_median():
    assert estimate([1, 2, 2, 8]) == 2
    assert high_disagreement([1, 2, 2, 8])
    assert not high_disagreement([2, 2, 3, 3])
