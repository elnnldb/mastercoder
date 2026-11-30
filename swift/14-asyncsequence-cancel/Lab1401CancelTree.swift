/// Lab 14-01 — Cancel trees
///
/// Parent cancel must stop child work. Return how many children finished
/// before cancellation took effect.

/// Run `count` child tasks that each sleep ~`workMs` then append their index.
/// Cancel the group after `cancelAfterMs`. Returns sorted finished indices.
public func runCancelTree(count: Int, workMs: UInt64, cancelAfterMs: UInt64) async -> [Int] {
    await withTaskGroup(of: Int?.self) { group in
        for i in 0..<count {
            group.addTask {
                try? await Task.sleep(nanoseconds: workMs * 1_000_000)
                if Task.isCancelled { return nil }
                return i
            }
        }
        try? await Task.sleep(nanoseconds: cancelAfterMs * 1_000_000)
        group.cancelAll()

        var finished: [Int] = []
        for await result in group {
            if let v = result { finished.append(v) }
        }
        return finished.sorted()
    }
}

/// Throws `CancellationError` if cancelled before `ms` elapses; otherwise returns.
public func cooperativeSleep(ms: UInt64) async throws {
    try await Task.sleep(nanoseconds: ms * 1_000_000)
}
