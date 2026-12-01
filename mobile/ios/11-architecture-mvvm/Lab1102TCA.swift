/// Lab 11-02 — TCA reducer sketch
/// WHY: Effects are explicit; easier to test than callback soup.
/// WORKED EXAMPLE: .refresh → loading then .loaded
/// HARD MODE: Wipe; rebuild blind.
public struct ListState: Equatable {
    public var loading: Bool = false
    public var items: [String] = []
    public init() {}
}

public enum ListAction: Equatable {
    case refresh
    case loaded([String])
}

public enum ListEffect: Equatable {
    case fetch
    case none
}

public func listReduce(_ state: inout ListState, _ action: ListAction) -> ListEffect {
    switch action {
    case .refresh:
        state.loading = true
        return .fetch
    case .loaded(let items):
        state.loading = false
        state.items = items
        return .none
    }
}
