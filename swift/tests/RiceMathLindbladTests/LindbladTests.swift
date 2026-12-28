import Foundation
import RiceMathLindblad
import XCTest

func camelCase(_ text: String) -> String {
    let parts = text.split(separator: "_").map(String.init)
    guard let first = parts.first else { return text }
    return first + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
}

final class CoverageTests: XCTestCase {
    /// Read the function names from the C header when the test runs.
    func headerNames() throws -> [String] {
        let header = try readText(repositoryRoot.appendingPathComponent("capi/include/ricemath_lindblad.h"))
        let expression = try NSRegularExpression(pattern: "rm_lindblad_(\\w+)\\(")
        let range = NSRange(header.startIndex..., in: header)
        let names = expression.matches(in: header, range: range).compactMap { match in
            Range(match.range(at: 1), in: header).map { String(header[$0]) }
        }
        try require(!names.isEmpty, "the header has no function")
        return names
    }

    func notInPackage() throws -> [String: String] {
        let text = try readText(repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv"))
        var found: [String: String] = [:]
        for line in text.split(separator: "\n") where !line.hasPrefix("#") {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            try require(cells.count == 2 && !cells[1].isEmpty, "bad line in not-in-this-package.tsv: \(line)")
            found[String(cells[0])] = String(cells[1])
        }
        return found
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        let skipped = try notInPackage()
        for name in skipped.keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), not in the header")
        }
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathLindblad")
        let sources = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }
            .map { try readText(folder.appendingPathComponent($0)) }
            .joined()
        let page = try readText(repositoryRoot.appendingPathComponent("swift/README.md"))
        var seen = Set<String>()
        for name in names where skipped[name] == nil {
            XCTAssertTrue(sources.contains("rm_lindblad_\(name)("), "no Swift call for \(name)")
            let base = name.hasSuffix("_f32") ? String(name.dropLast(4)) : name
            XCTAssertTrue(page.contains("`\(camelCase(base))("), "the page has no line for \(name)")
            XCTAssertTrue(seen.insert(name).inserted, "duplicate \(name)")
        }
        print("Swift coverage: \(seen.count) C functions have a call, \(skipped.count) have a reason")
    }

    func testPageIsComplete() throws {
        let page = try readText(repositoryRoot.appendingPathComponent("swift/README.md"))
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"))
        XCTAssertTrue(page.contains("## Release notes"))
    }
}

final class ReplayTests: XCTestCase {
    func testReplayAgreesWithTheJavaData() throws {
        let rows = try loadRows()
        let failures = Failures()
        let start = Date()
        onBigStack([{
            for row in rows {
                do { try replay(row) } catch { failures.add("\(error)") }
            }
        }])
        XCTAssertEqual(failures.all, [])
        try reportMissing(rows)
        print("Swift replay: \(rows.count) rows, identical bits (\(Date().timeIntervalSince(start)) s)")
    }

    /// A function with no replay data is named here with the reason. It is not a failure.
    func reportMissing(_ rows: [Row]) throws {
        let coverage = CoverageTests()
        let skipped = try coverage.notInPackage()
        var have = Set<String>()
        for row in rows { have.insert("\(row.single ? "f32" : "f64"):\(row.name)") }
        let helpers: Set<String> = ["error_kind", "error_kind_name", "version"]
        for name in try coverage.headerNames() where skipped[name] == nil && !helpers.contains(name) {
            let single = name.hasSuffix("_f32")
            let base = single ? String(name.dropLast(4)) : name
            if !have.contains("\(single ? "f32" : "f64"):\(base)") {
                print("no replay data for \(name): the transport has no row for this function")
            }
        }
    }

    func testFourThreadsReplayTheSameRows() throws {
        let rows = try loadRows()
        let failures = Failures()
        let job: @Sendable () -> Void = {
            for row in rows {
                do { try replay(row) } catch { failures.add("\(error)") }
            }
        }
        onBigStack([job, job, job, job])
        XCTAssertEqual(failures.all, [])
    }
}

final class ErrorTests: XCTestCase {
    func testDestroyWritesTheOperator() throws {
        var out = [Double](repeating: 0, count: 8)
        try Lindblad.destroy(2, &out)
        XCTAssertEqual(out[2], 1, accuracy: 1e-15)
        var single = [Float](repeating: 0, count: 8)
        try Lindblad.destroy(2, &single)
        XCTAssertEqual(single[2], 1, accuracy: 1e-6)
    }

    func testInvalidDimensionThrowsWithItsField() {
        var out = [Double](repeating: 0, count: 8)
        XCTAssertThrowsError(try Lindblad.destroy(0, &out)) { error in
            guard let failure = error as? LindbladError else { return XCTFail("\(error)") }
            XCTAssertEqual(failure.kind, .invalidInput)
            XCTAssertEqual(failure.field, "d")
            XCTAssertFalse(failure.reason.isEmpty)
            XCTAssertEqual(failure.argument, 1)
            XCTAssertEqual(Lindblad.errorKind(failure.code), .invalidInput)
            XCTAssertFalse(Lindblad.errorKindName(failure.code).isEmpty)
        }
    }

    func testShortBufferLeavesTheOutputAndClearsTheNumbers() {
        var out = [Double](repeating: 7, count: 2)
        XCTAssertThrowsError(try Lindblad.destroy(2, &out)) { error in
            guard let failure = error as? LindbladError else { return XCTFail("\(error)") }
            XCTAssertEqual(failure.field, "out")
            XCTAssertEqual(failure.set, 0)
            XCTAssertEqual(failure.expected, 0)
            XCTAssertEqual(failure.found, 0)
        }
        XCTAssertEqual(out, [7, 7])
    }

    func testOddComplexArrayIsRejectedBeforeTheCall() {
        var out = [Double](repeating: 0, count: 3)
        XCTAssertThrowsError(try Lindblad.destroy(2, &out)) { error in
            XCTAssertEqual((error as? LindbladError)?.kind, .invalidInput)
        }
    }

    func testNegativeThermalPopulationIsRejected() {
        var out = [Double](repeating: 0, count: 8)
        XCTAssertThrowsError(try Lindblad.thermalState(2, -1.0, &out))
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(Lindblad.version().isEmpty)
    }

    func testResultTypesAreSendable() {
        func needsSendable<T: Sendable>(_ value: T) {}
        needsSendable(Complex(re: 1, im: 2))
        needsSendable(Complex32(re: 1, im: 2))
        needsSendable(LindbladErrorKind.panic)
    }
}
