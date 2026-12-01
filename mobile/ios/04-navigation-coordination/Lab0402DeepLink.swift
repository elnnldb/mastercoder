import Foundation
/// Lab 04-02 — Deep link route parse
/// WHY: Unvalidated deep links become open redirects / crashy routes.
/// WORKED EXAMPLE: myapp://item/7 → .item(7)
/// HARD MODE: Wipe; rebuild blind.
public enum DeepRoute: Equatable {
    case home, item(Int), settings, unknown
}

public func parseDeepLink(_ url: String) -> DeepRoute {
    guard let u = URL(string: url), u.scheme == "myapp" else { return .unknown }
    let parts = u.pathComponents.filter { $0 != "/" }
    if u.host == "home" || (parts.isEmpty && u.host == nil) { return .home }
    if u.host == "settings" { return .settings }
    if u.host == "item", let id = parts.first.flatMap(Int.init) { return .item(id) }
    if parts.first == "item", let id = parts.dropFirst().first.flatMap(Int.init) {
        return .item(id)
    }
    // myapp://item/7 → host=item, path=/7
    if u.host == "item", let id = Int(u.path.trimmingCharacters(in: CharacterSet(charactersIn: "/"))) {
        return .item(id)
    }
    return .unknown
}
