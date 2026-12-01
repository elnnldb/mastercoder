/// Lab 01-01 — Scene phase state machine
/// WHY: Wrong transitions drop work or double-refresh on resume.
/// WORKED EXAMPLE: inactive→background→active is valid.
/// HARD MODE: Wipe; rebuild blind.
public enum ScenePhase: String, Equatable {
    case active, inactive, background
}

public enum SceneEvent: String {
    case willResignActive, didEnterBackground, willEnterForeground, didBecomeActive
}

public func applyScene(phase: ScenePhase, event: SceneEvent) -> ScenePhase? {
    switch (phase, event) {
    case (.active, .willResignActive): return .inactive
    case (.inactive, .didEnterBackground): return .background
    case (.background, .willEnterForeground): return .inactive
    case (.inactive, .didBecomeActive): return .active
    default: return nil
    }
}
