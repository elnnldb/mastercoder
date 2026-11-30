/// Lab 09-02 — Spy/fake
public protocol NotifierPort {
    mutating func send(userId: String, message: String)
}

public struct SpyNotifier: NotifierPort {
    public var calls: [(String, String)] = []
    public init() {}
    public mutating func send(userId: String, message: String) {
        calls.append((userId, message))
    }
}

public struct UserService {
    public var notifier: SpyNotifier
    public init(notifier: SpyNotifier) { self.notifier = notifier }
    public mutating func welcome(userId: String, name: String) {
        notifier.send(userId: userId, message: "Welcome \(name)")
    }
}
