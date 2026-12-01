/// Lab 03-02 — Responder chain sketch
/// WHY: Events bubble; first handler that accepts wins.
/// WORKED EXAMPLE: child declines → parent handles.
/// HARD MODE: Wipe; rebuild blind.
public protocol Responder: AnyObject {
    var next: Responder? { get }
    func handle(_ event: String) -> Bool
}

public final class ChainNode: Responder {
    public var next: Responder?
    public var accepts: Set<String>
    public private(set) var handled: [String] = []
    public init(accepts: Set<String>, next: Responder? = nil) {
        self.accepts = accepts
        self.next = next
    }
    public func handle(_ event: String) -> Bool {
        if accepts.contains(event) {
            handled.append(event)
            return true
        }
        return next?.handle(event) ?? false
    }
}
