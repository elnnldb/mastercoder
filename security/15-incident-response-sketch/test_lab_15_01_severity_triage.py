from lab_10_01_classify_label import Classification
from lab_15_01_severity_triage import Sev, triage

def test_sev1():
    assert triage(classification=Classification.RESTRICTED, external=True, confirmed=True) == Sev.SEV1

def test_unconfirmed():
    assert triage(classification=Classification.PUBLIC, external=False, confirmed=False) == Sev.SEV4
