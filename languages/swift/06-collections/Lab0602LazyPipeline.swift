/// Lab 06-02 — lazy map/filter
public func evenSquares(_ xs: [Int]) -> [Int] {
    Array(xs.lazy.filter { $0 % 2 == 0 }.map { $0 * $0 })
}
