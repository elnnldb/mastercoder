import Foundation
/// Lab 03-01 — TaskGroup gather/settle
public func runAll(_ values: [String]) async -> [String] {
    await withTaskGroup(of: String.self) { group in
        for v in values {
            group.addTask { v }
        }
        var out: [String] = []
        for await x in group { out.append(x) }
        return out.sorted()
    }
}

public func runSettle(_ oks: [Bool]) async -> (ok: Int, err: Int) {
    await withTaskGroup(of: Result<Void, Error>.self) { group in
        for ok in oks {
            group.addTask {
                if ok { return .success(()) }
                return .failure(NSError(domain: "t", code: 1))
            }
        }
        var okCount = 0, errCount = 0
        for await r in group {
            switch r {
            case .success: okCount += 1
            case .failure: errCount += 1
            }
        }
        return (okCount, errCount)
    }
}
