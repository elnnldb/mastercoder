from lab_15_02_self_service_catalog import Catalog, CatalogItem, RequestState


def test_catalog():
    c = Catalog()
    c.add_item(CatalogItem("env", "Dev env", 3, "/docs/env"))
    req = c.request("env", "dev")
    assert req.state == RequestState.OPEN
    assert c.estimate_cost("env", 2) == 6
    c.fulfill(req)
    assert req.state == RequestState.FULFILLED
