/// Lab 01-02 — Background task budget
/// WHY: Exceeding BG time gets the process suspended mid-write.
/// WORKED EXAMPLE: begin/end with remaining seconds.
/// HARD MODE: Wipe; rebuild blind.
public struct BackgroundBudget {
    public private(set) var remaining: Double
    public private(set) var activeTasks: Int = 0
    public init(seconds: Double) { remaining = seconds }
    public mutating func beginTask() -> Bool {
        guard remaining > 0 else { return false }
        activeTasks += 1
        return true
    }
    public mutating func endTask() {
        activeTasks = max(0, activeTasks - 1)
    }
    public mutating func tick(_ dt: Double) {
        remaining = max(0, remaining - dt)
    }
    public var expired: Bool { remaining <= 0 }
}
