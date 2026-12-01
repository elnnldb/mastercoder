from lab_06_01_sbom_parse import parse_sbom

def test_parse():
    doc = {"components": [
        {"name": "requests", "version": "2.31.0", "purl": "pkg:pypi/requests@2.31.0"},
        {"name": "local", "version": "1.0"},
    ]}
    comps = parse_sbom(doc)
    assert comps[0].purl == "pkg:pypi/requests@2.31.0"
    assert comps[1].purl.startswith("pkg:generic/local@")
