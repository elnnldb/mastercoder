from lab_11_02_pinned_vs_pageable import effective_bandwidth, faster_choice


def test_pinned_faster():
    assert effective_bandwidth(12e9, pinned=True) > effective_bandwidth(12e9, pinned=False)
    assert faster_choice(1 << 20, 12e9) == "pinned"
