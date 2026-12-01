from lab_12_01_mask_pii import mask_email, mask_phone

def test_mask():
    assert mask_email("alice@example.com") == "a***@example.com"
    assert mask_phone("+1 (555) 123-9876") == "***-***-9876"
