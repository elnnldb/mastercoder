import Foundation
/// Lab 09-01 — APS payload parse
/// WHY: Malformed push payloads crash handlers or drop deep links.
/// WORKED EXAMPLE: aps.alert + custom type.
/// HARD MODE: Wipe; rebuild blind.
public struct PushPayload: Equatable {
    public var alert: String?
    public var badge: Int?
    public var type: String?
    public var itemId: String?
}

public func parseAPS(_ userInfo: [String: Any]) -> PushPayload {
    let aps = userInfo["aps"] as? [String: Any] ?? [:]
    var alert: String?
    if let s = aps["alert"] as? String { alert = s }
    else if let d = aps["alert"] as? [String: Any] { alert = d["body"] as? String }
    return PushPayload(
        alert: alert,
        badge: aps["badge"] as? Int,
        type: userInfo["type"] as? String,
        itemId: userInfo["itemId"] as? String
    )
}
