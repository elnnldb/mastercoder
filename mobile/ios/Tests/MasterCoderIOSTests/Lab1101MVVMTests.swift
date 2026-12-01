import XCTest
@testable import MasterCoderIOS

final class Lab1101MVVMTests: XCTestCase {
    func testLoad() {
        let vm = ItemListViewModel(repo: FakeItemRepo(result: .success(["a"])))
        vm.load()
        XCTAssertEqual(vm.items, ["a"])
        XCTAssertNil(vm.error)
        let bad = ItemListViewModel(repo: FakeItemRepo(result: .failure(NSError(domain: "t", code: 1))))
        bad.load()
        XCTAssertEqual(bad.error, "failed")
    }
}
