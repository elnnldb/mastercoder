from lab_11_01_pcie_budget import transfer_seconds, overlaps_compute


def test_transfer():
    n = 256 * 1024 * 1024
    t = transfer_seconds(n, 12e9, 10e-6)
    assert 0.02 < t < 0.03
    assert overlaps_compute(0.02, 0.05) == 0.05
