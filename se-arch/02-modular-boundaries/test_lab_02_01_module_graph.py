from lab_02_01_module_graph import ModuleGraph


def test_edges():
    g = ModuleGraph()
    g.add("api", "domain")
    g.add("infra", "domain")
    assert g.depends_on("api") == {"domain"}
    assert "infra" in g.modules()


def test_layer_policy():
    g = ModuleGraph()
    allowed = {"api": {"domain"}, "infra": {"domain"}, "domain": set()}
    assert g.layer_ok("api", "domain", allowed)
    assert not g.layer_ok("api", "infra", allowed)
