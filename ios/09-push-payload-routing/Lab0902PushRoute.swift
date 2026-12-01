/// Lab 09-02 — Notification routing
/// WHY: Taps must land on the right screen without privilege escalation.
/// WORKED EXAMPLE: type=item → .item(id); unknown → .inbox
/// HARD MODE: Wipe; rebuild blind.
public enum PushDestination: Equatable {
    case inbox, item(String), settings
}

public func routePush(_ payload: PushPayload) -> PushDestination {
    switch payload.type {
    case "item":
        if let id = payload.itemId, !id.isEmpty { return .item(id) }
        return .inbox
    case "settings": return .settings
    default: return .inbox
    }
}
