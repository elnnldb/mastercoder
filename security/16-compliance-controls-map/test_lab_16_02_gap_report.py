from lab_16_01_control_map import CONTROLS
from lab_16_02_gap_report import gaps, compliant

def test_gaps():
    present = set()
    g = gaps(present, ["logging"])
    assert g["logging"] == sorted(CONTROLS["logging"])
    all_ev = set().union(*CONTROLS.values())
    assert compliant(all_ev)
