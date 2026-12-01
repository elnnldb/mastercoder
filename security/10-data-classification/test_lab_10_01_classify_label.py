from lab_10_01_classify_label import Classification, classify_field, highest

def test_fields():
    assert classify_field("ssn") == Classification.RESTRICTED
    assert classify_field("headline") == Classification.PUBLIC

def test_highest():
    assert highest([Classification.PUBLIC, Classification.CONFIDENTIAL]) == Classification.CONFIDENTIAL
