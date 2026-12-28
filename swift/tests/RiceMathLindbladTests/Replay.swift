import Foundation
import RiceMathLindblad

struct ReplayFailure: Error, CustomStringConvertible {
    let message: String
    var description: String { message }
}

func require(_ condition: Bool, _ message: @autoclosure () -> String) throws {
    if !condition { throw ReplayFailure(message: message()) }
}

/// The folder of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

func readText(_ path: URL) throws -> String {
    do {
        return try String(contentsOf: path, encoding: .utf8)
    } catch {
        throw ReplayFailure(message: "cannot read \(path.path): \(error)")
    }
}

func bits(_ encoded: String) throws -> [Double] {
    if encoded == "-" { return [] }
    return try encoded.split(separator: ";").map { word in
        guard let value = UInt64(word, radix: 16) else {
            throw ReplayFailure(message: "bad word \(word)")
        }
        return Double(bitPattern: value)
    }
}

struct Row: Sendable {
    let single: Bool
    let id: String
    let name: String
    let input: [Double]
    let expected: [Double]
    let code: Int32
    let field: String

    init(line: String) throws {
        let cells = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        try require(cells.count == 8 && cells[0] == "R", "invalid row")
        single = cells[1] == "f32"
        id = cells[3]
        let parts = cells[3].split(separator: ":").map(String.init)
        try require(parts.count == 3, "invalid case id \(cells[3])")
        name = parts[2]
        input = try bits(cells[4])
        expected = try bits(cells[5])
        guard let status = Int32(cells[6]) else {
            throw ReplayFailure(message: "invalid status in \(cells[3])")
        }
        code = status
        field = cells[7]
    }
}

/// Gives the arguments of one row in the order of the C parameters.
final class RowSource: ArgSource {
    let row: Row
    var offset = 0
    var d = 2
    var ratesCount = 0
    var samples = 0

    init(_ row: Row) { self.row = row }

    private func number() -> Double {
        let value = offset < row.input.count ? row.input[offset] : 0
        offset += 1
        return value
    }

    func size(_ name: String) -> Int {
        let first = offset == 0
        let value = Int(number())
        if first && (name == "d" || name == "n") { d = value }
        return value
    }

    func real() -> Double { number() }

    func array(complex: Bool, rest: Bool) -> [Double] {
        var count = row.input.count - offset
        if !rest {
            count = Int(number()) * (complex ? 2 : 1)
            if !complex { ratesCount = count }
        }
        let end = min(offset + max(count, 0), row.input.count)
        let taken = Array(row.input[offset..<end])
        offset += count
        return taken
    }

    func buffer(_ name: String) -> Int {
        let n = d >= 1 && d <= (row.name == "complex_expm" ? 256 : 16) ? d * d : 0
        let small = min(n, d)
        switch name {
        case "work": return 2 * (4 * n * n + 12 * n + 4 * min(d, 256))
        case "values": return small
        case "vectors": return 2 * n
        default: break
        }
        let real = ["bloch_vector", "hermitian_eigenvalues", "jump_probabilities"]
        var count = n
        switch row.name {
        case "liouvillian", "propagator": count = n * n
        case "bloch_vector": count = 3
        case "normalize_ket", "apply_jump", "coherent_ket", "no_jump_evolve",
            "jump_trajectory", "hermitian_eigenvalues": count = small
        case "jump_probabilities": count = ratesCount
        case "correlation_series":
            samples = Int(number())
            count = samples
        default: break
        }
        return count * (real.contains(row.name) ? 1 : 2)
    }
}

final class OracleCache: @unchecked Sendable {
    private let lock = NSLock()
    private var tables: [String: [[String]]] = [:]

    func table(_ stem: String) throws -> [[String]] {
        lock.lock()
        defer { lock.unlock() }
        if let known = tables[stem] { return known }
        let folder = stem.hasPrefix("values") ? "tests/fixtures" : "tests/data"
        let text = try readText(repositoryRoot.appendingPathComponent("\(folder)/\(stem).tsv"))
        let rows = text.split(separator: "\n", omittingEmptySubsequences: true)
            .filter { !$0.hasPrefix("#") }
            .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
        tables[stem] = rows
        return rows
    }
}

let oracleCache = OracleCache()

func numbers(_ text: String) throws -> [Double] {
    if text == "-" { return [] }
    return try text.split(separator: ";").map { word in
        guard let value = Double(word) else {
            throw ReplayFailure(message: "bad number \(word)")
        }
        return value
    }
}

/// Compare with the independent values at the bound of the replayed row.
func checkOracle(_ row: Row, _ actual: [Double]) throws {
    let id = row.id.split(separator: ":").map(String.init)
    let table = try oracleCache.table(id[0])
    guard let index = Int(id[1]), index < table.count else {
        throw ReplayFailure(message: "no oracle row \(row.id)")
    }
    let header = table[0]
    let source = table[index]
    func cell(_ name: String) throws -> String {
        guard let position = header.firstIndex(of: name), position < source.count else {
            throw ReplayFailure(message: "no column \(name) in \(row.id)")
        }
        return source[position]
    }
    try require(try cell("function") == row.name, row.id)
    if try cell("error") != "-" { return }
    let expected = try numbers(try cell("o"))
    let scale: Double = row.single ? Double(Float.ulpOfOne) : Double.ulpOfOne
    let factor = (Double(try cell("k")) ?? .nan) * scale * (Double(try cell("scale")) ?? .nan)
    let offset = row.name == "evolve_adaptive" ? 1 : 0
    try require(actual.count - offset >= expected.count, "\(row.id) oracle length")
    let independent = try numbers(try cell("x"))
    for i in 0..<expected.count {
        let value = actual[i + offset]
        try require(abs(value - expected[i]) <= factor, "\(row.id) oracle tolerance at \(i)")
        if !independent.isEmpty {
            let allowed = factor + abs(independent[i] - expected[i])
            try require(abs(value - independent[i]) <= allowed, "\(row.id) independent at \(i)")
        }
    }
}

func replay(_ row: Row) throws {
    let source = RowSource(row)
    var actual: [Double] = []
    do {
        actual = try dispatch(row.name, single: row.single, source)
        try require(row.code == 0, "\(row.id) expected native rejection")
    } catch let error as LindbladError {
        try require(source.offset == row.input.count, "\(row.id) unused input")
        try require(error.code == row.code, "\(row.id): \(error)")
        try require((error.field.isEmpty ? "-" : error.field) == row.field, "\(row.id): \(error)")
        return
    }
    try require(source.offset == row.input.count, "\(row.id) unused input")
    try checkOracle(row, actual)
    try require(actual.count == row.expected.count, "\(row.id) output length")
    for (i, value) in actual.enumerated() {
        try require(
            value.bitPattern == row.expected[i].bitPattern,
            "\(row.id) bits differ at \(i): \(value) / \(row.expected[i])")
    }
}

func loadRows() throws -> [Row] {
    guard let path = ProcessInfo.processInfo.environment["RICEMATH_REPLAY_DATA"] else {
        throw ReplayFailure(message: "RICEMATH_REPLAY_DATA is not set")
    }
    var lines = try readText(URL(fileURLWithPath: path)).split(
        separator: "\n", omittingEmptySubsequences: true
    ).map(String.init)
    let end = lines.popLast() ?? ""
    try require(!lines.isEmpty && end == "END \(lines.count)", "transport terminator")
    return try lines.map { try Row(line: $0) }
}

final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [String] = []

    func add(_ text: String) {
        lock.lock()
        items.append(text)
        lock.unlock()
    }

    var all: [String] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}

/// Run one job on a thread with 64 MiB of stack. Large matrices need at least 16 MiB.
func onBigStack(_ jobs: [@Sendable () -> Void]) {
    let done = DispatchSemaphore(value: 0)
    for job in jobs {
        let thread = Thread {
            job()
            done.signal()
        }
        thread.stackSize = 64 << 20
        thread.start()
    }
    for _ in jobs { done.wait() }
}
