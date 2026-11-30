/// Lab 11-02 — Target dependency helpers
public func dependsOn(from: String, to: String, edges: [(String, String)]) -> Bool {
    edges.contains { $0.0 == from && $0.1 == to }
}

public func topoHint(aBeforeB: Bool) -> [String] {
    aBeforeB ? ["A", "B"] : ["B", "A"]
}
