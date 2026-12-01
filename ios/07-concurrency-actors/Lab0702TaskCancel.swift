/// Lab 07-02 — Task cancellation
/// WHY: Abandoned tasks leak work after pop/dismiss.
/// WORKED EXAMPLE: cooperative cancel stops loop early.
/// HARD MODE: Wipe; rebuild blind.
public func cancellableSum(upTo n: Int, isCancelled: () -> Bool) -> Int {
    var sum = 0
    for i in 1...n {
        if isCancelled() { return sum }
        sum += i
    }
    return sum
}
