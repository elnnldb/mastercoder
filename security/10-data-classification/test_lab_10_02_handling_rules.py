from lab_10_01_classify_label import Classification
from lab_10_02_handling_rules import controls_for, allows_export

def test_restricted():
    c = controls_for(Classification.RESTRICTED)
    assert "encrypt_rest" in c and "no_export" in c
    assert not allows_export(Classification.RESTRICTED)

def test_public_export_ok():
    assert allows_export(Classification.PUBLIC)
