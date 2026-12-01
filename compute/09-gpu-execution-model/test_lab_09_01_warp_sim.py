from lab_09_01_warp_sim import WARP, FULL, active_lanes, divergent_passes


def test_uniform():
    assert divergent_passes(FULL) == 1
    assert divergent_passes(0) == 1  # all else


def test_diverge():
    half = (1 << (WARP // 2)) - 1
    assert divergent_passes(half) == 2
    assert active_lanes(half) == 16
