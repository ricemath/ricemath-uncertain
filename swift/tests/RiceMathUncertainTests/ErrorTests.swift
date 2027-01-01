import RiceMathUncertain
import XCTest

final class ErrorTests: XCTestCase {
    func testNegativeStdDevThrowsInvalidStdDev() {
        XCTAssertThrowsError(try Uncertain.newInput(1.0, -0.5)) { error in
            guard let e = error as? UncertainError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidStdDev)
            XCTAssertEqual(e.function, "rm_uncertain_new")
            XCTAssertEqual(e.statusName, "invalid_std_dev")
        }
    }

    func testWholeNumberExactOrRefused() throws {
        let ok = try Uncertain.exact(Int64(1) << 53)
        XCTAssertEqual(try ok.nominal(), Double(Int64(1) << 53))
        XCTAssertEqual(try ok.stdDev(), 0.0)
        XCTAssertThrowsError(try Uncertain.exact((Int64(1) << 53) + 1)) { error in
            guard let e = error as? UncertainError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .inexactInteger)
            XCTAssertEqual(e.statusName, "inexact_integer")
        }
    }

    func testFloatOverloadsAgreeWithDouble() throws {
        let a = try Uncertain.newInput(Float(2.5), Float(0.5))
        let b = try Uncertain.newInput(2.5, 0.5)
        XCTAssertEqual(try a.nominal(), try b.nominal())
        XCTAssertEqual(try a.stdDev(), try b.stdDev())
        XCTAssertEqual(try a.powf(Float(2)).nominal(), try b.powf(2.0).nominal(), accuracy: 1e-12)
    }

    func testDimensionMismatchAndNotSymmetric() {
        XCTAssertThrowsError(try Uncertain.correlatedValues([1, 2], [[1.0]])) { error in
            XCTAssertNotNil(error as? UncertainError)
        }
        XCTAssertThrowsError(try Uncertain.correlatedValues([1, 2], [[1, 0.5], [0.1, 1]])) { error in
            XCTAssertEqual((error as? UncertainError)?.kind, .notSymmetric)
        }
    }

    func testDerivativeOfNonInputThrowsNotAnInput() throws {
        let x = try Uncertain.newInput(2, 0.1)
        let w = try Uncertain.newInput(1, 0.1)
        let y = try x.mul(w)
        XCTAssertThrowsError(try y.derivative(try x.add(w))) { error in
            XCTAssertEqual((error as? UncertainError)?.kind, .notAnInput)
        }
    }

    func testMathDomainErrorGivesNaNAndDoesNotThrow() throws {
        let x = try Uncertain.newInput(-1, 0.1)
        XCTAssertTrue(try x.ln().nominal().isNaN)
    }

    func testFormatParseAndWeightedMean() throws {
        XCTAssertEqual(try Uncertain.format(12.0, 0.072, digits: 2, style: 0), "12.000+/-0.072")
        XCTAssertEqual(try Uncertain.format(Float(12.0), Float(0.5), digits: 1, style: 0), "12.0+/-0.5")
        let p = try Uncertain.parse("1.5(2)")
        XCTAssertEqual(p.value, 1.5, accuracy: 1e-12)
        XCTAssertEqual(p.uncertainty, 0.2, accuracy: 1e-12)
        XCTAssertThrowsError(try Uncertain.parse("")) { XCTAssertEqual(($0 as? UncertainError)?.status, 21) }
        let m = try Uncertain.weightedMean([1.0, 3.0], [1.0, 1.0])
        XCTAssertEqual(m.mean, 2.0, accuracy: 1e-12)
        XCTAssertEqual(try Uncertain.weightsOfMean([1, 1]), [0.5, 0.5])
        XCTAssertTrue(try Uncertain.agreesWithin(1, 0.1, 1.1, 0.1))
    }

    func testRatioIntervalAndCovarianceMatrix() throws {
        let r = try Uncertain.ratioInterval(10, 0.1, 2, 0.1)
        XCTAssertEqual(r.kind, .bounded)
        XCTAssertLessThan(r.low, 5.0)
        XCTAssertGreaterThan(r.high, 5.0)
        let v = try Uncertain.correlatedValues([1, 2], [[1, 0.5], [0.5, 4]])
        let c = try Uncertain.covarianceMatrix(v)
        XCTAssertEqual(c[0][1], 0.5, accuracy: 1e-12)
        XCTAssertEqual(try v[0].correlation(v[1]), 0.25, accuracy: 1e-12)
        XCTAssertFalse(Uncertain.version.isEmpty)
    }
}
