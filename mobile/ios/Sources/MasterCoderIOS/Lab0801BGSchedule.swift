/// Lab 08-01 — BG task schedule model
/// WHY: System decides timing; apps request earliest begin date.
/// WORKED EXAMPLE: schedule identifier + earliest.
/// HARD MODE: Wipe; rebuild blind.
public struct BGTaskRequest: Equatable {
    public var identifier: String
    public var earliestBeginDate: Double // epoch seconds sketch
    public init(identifier: String, earliestBeginDate: Double) {
        self.identifier = identifier
        self.earliestBeginDate = earliestBeginDate
    }
}

public struct BGScheduler {
    public private(set) var pending: [BGTaskRequest] = []
    public init() {}
    public mutating func submit(_ req: BGTaskRequest) {
        pending.removeAll { $0.identifier == req.identifier }
        pending.append(req)
    }
    public mutating func cancel(_ id: String) {
        pending.removeAll { $0.identifier == id }
    }
}
