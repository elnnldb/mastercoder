from lab_06_01_io_image import IoImage
from lab_06_02_scan_cycle import scan_once


def test_scan():
    img = IoImage(2, 1)
    assert scan_once(img, [True, True], period_ms=10, elapsed_ms=5) is False
    assert img.outputs[0] is True
    assert scan_once(img, [True, False], period_ms=10, elapsed_ms=12) is True
