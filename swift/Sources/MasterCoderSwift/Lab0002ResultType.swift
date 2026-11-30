/// Lab 00-02 — Result
/// WHY: Result makes success/failure explicit at boundaries.
/// WORKED EXAMPLE: divide 10/2=5; /0 failure.
public enum MathError: Error, Equatable { case divideByZero }

public func divide(_ a: Int, by b: Int) -> Result<Int, MathError> {
    guard b != 0 else { return .failure(.divideByZero) }
    return .success(a / b)
}

public func doublePositive(_ n: Int) -> Result<Int, MathError> {
    // reuse error type for lab brevity
    guard n > 0 else { return .failure(.divideByZero) }
    return .success(n * 2)
}
