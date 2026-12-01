/// Lab 03-01 — Coordinator bridge (pure)
/// WHY: UIKit navigation logic belongs outside VC subclasses for testability.
/// WORKED EXAMPLE: start → showDetail(id) pushes route.
/// HARD MODE: Wipe; rebuild blind.
/// UIKit wiring: UINavigationController.push — device/mac Catalyst only.
public enum Route: Equatable {
    case list, detail(String), settings
}

public final class AppCoordinator {
    public private(set) var stack: [Route] = []
    public init() {}
    public func start() { stack = [.list] }
    public func showDetail(id: String) { stack.append(.detail(id)) }
    public func showSettings() { stack.append(.settings) }
    public func pop() { if stack.count > 1 { stack.removeLast() } }
}
