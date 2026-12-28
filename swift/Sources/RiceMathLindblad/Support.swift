// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_lindblad.h.
import CRiceMathLindblad

/// The kind of a native failure.
public enum LindbladErrorKind: Int32, Sendable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// A double precision complex number.
public struct Complex: Sendable, Equatable {
    public var re: Double
    public var im: Double

    public init(re: Double, im: Double) {
        self.re = re
        self.im = im
    }
}

/// A single precision complex number.
public struct Complex32: Sendable, Equatable {
    public var re: Float
    public var im: Float

    public init(re: Float, im: Float) {
        self.re = re
        self.im = im
    }
}

/// A rejected call. It holds every field of the C error detail.
public struct LindbladError: Error, Sendable, CustomStringConvertible {
    public let code: Int32
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double
    public let field: String
    public let reason: String

    /// The kind of the failure.
    public var kind: LindbladErrorKind {
        LindbladErrorKind(rawValue: code & 0xff) ?? .unknownError
    }

    /// The one-based position of the argument, or zero.
    public var argument: Int { Int(code >> 8) }

    public var description: String { "\(kind): \(field): \(reason)" }

    init(code: Int32, detail: RmLindbladErrorDetail) {
        self.code = code
        self.set = detail.set
        self.expected = detail.expected
        self.found = detail.found
        self.index = detail.index
        self.expectedValue = detail.expected_value
        self.foundValue = detail.found_value
        self.field = nativeText(detail.field)
        self.reason = nativeText(detail.reason)
    }

    init(field: String, reason: String) {
        self.code = 1
        self.set = 0
        self.expected = 0
        self.found = 0
        self.index = 0
        self.expectedValue = 0
        self.foundValue = 0
        self.field = field
        self.reason = reason
    }
}

func nativeText<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func checkStatus(_ code: Int32, _ detail: RmLindbladErrorDetail) throws {
    if code != 0 { throw LindbladError(code: code, detail: detail) }
}

func requireEven<R>(_ values: [R], _ field: String) throws {
    if values.count % 2 != 0 {
        throw LindbladError(field: field, reason: "a complex array has an odd length")
    }
}

/// A copy of an array in memory that the C library can read and write.
final class Native<R: BinaryFloatingPoint> {
    let raw: UnsafeMutableRawPointer
    let bytes: Int

    init(_ values: [R]) {
        let size = values.count * MemoryLayout<R>.stride
        let block = UnsafeMutableRawPointer.allocate(byteCount: max(size, 16), alignment: 16)
        block.initializeMemory(as: UInt8.self, repeating: 0, count: max(size, 16))
        if size > 0 {
            values.withUnsafeBytes { block.copyMemory(from: $0.baseAddress!, byteCount: size) }
        }
        self.raw = block
        self.bytes = size
    }

    deinit { raw.deallocate() }

    func pointer<T>(_ type: T.Type) -> UnsafeMutablePointer<T> {
        raw.assumingMemoryBound(to: T.self)
    }

    func read(into values: inout [R]) {
        if bytes > 0 {
            values.withUnsafeMutableBytes { $0.baseAddress!.copyMemory(from: raw, byteCount: bytes) }
        }
    }
}
