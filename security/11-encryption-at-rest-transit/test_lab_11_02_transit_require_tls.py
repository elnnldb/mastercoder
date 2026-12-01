from lab_10_01_classify_label import Classification
from lab_11_02_transit_require_tls import transit_allowed

def test_https_required():
    assert transit_allowed("https://api.example.com/x", Classification.CONFIDENTIAL)
    assert not transit_allowed("http://api.example.com/x", Classification.CONFIDENTIAL)
    assert transit_allowed("http://cdn.example.com/a.js", Classification.PUBLIC)
