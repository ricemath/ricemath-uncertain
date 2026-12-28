import Foundation
import RiceMathUncertain
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsShareOneValue() throws {
        let shared = try Uncertain.newInput(4.0, 0.02)
        let box = Box()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<500 {
                do {
                    let y = try shared.mul(shared).sqrt()
                    box.add(try y.nominal())
                } catch {
                    box.fail()
                }
            }
        }
        XCTAssertEqual(box.failures, 0)
        XCTAssertEqual(box.values.count, 2000)
        XCTAssertTrue(box.values.allSatisfy { abs($0 - 4.0) < 1e-12 })
    }

    func testFourThreadsMakeTheirOwnValues() {
        let box = Box()
        DispatchQueue.concurrentPerform(iterations: 4) { i in
            for j in 0..<200 {
                do {
                    let x = try Uncertain.newInput(Double(i + 1), 0.1)
                    let y = try x.add(try Uncertain.exact(Double(j)))
                    box.add(try y.nominal() - Double(i + 1) - Double(j))
                } catch {
                    box.fail()
                }
            }
        }
        XCTAssertEqual(box.failures, 0)
        XCTAssertEqual(box.values.count, 800)
        XCTAssertTrue(box.values.allSatisfy { $0 == 0 })
    }
}
