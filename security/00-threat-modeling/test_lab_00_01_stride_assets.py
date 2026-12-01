from lab_00_01_stride_assets import Asset, Stride, inventory, threats_for

def test_session_token_threats():
    tok = next(a for a in inventory() if a.name == "session_token")
    t = threats_for(tok)
    assert Stride.INFORMATION_DISCLOSURE in t
    assert Stride.SPOOFING in t
    assert Stride.DENIAL_OF_SERVICE in t

def test_public_copy_still_integrity():
    pub = next(a for a in inventory() if a.name == "public_marketing_copy")
    t = threats_for(pub)
    assert Stride.TAMPERING in t
    assert Stride.INFORMATION_DISCLOSURE not in t
