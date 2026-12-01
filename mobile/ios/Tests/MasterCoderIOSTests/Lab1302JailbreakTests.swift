import XCTest
@testable import MasterCoderIOS

final class Lab1302JailbreakTests: XCTestCase {
    func testRisk() {
        XCTAssertEqual(riskTier(jailbreakRiskScore(suspiciousPathsPresent: [], writableSystem: false)), "low")
        XCTAssertEqual(riskTier(jailbreakRiskScore(suspiciousPathsPresent: ["a"], writableSystem: false)), "medium")
        XCTAssertEqual(riskTier(jailbreakRiskScore(suspiciousPathsPresent: ["a","b"], writableSystem: true)), "high")
    }
}
