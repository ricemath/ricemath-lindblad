using System.Runtime.InteropServices;

namespace RiceMath.Lindblad;

/// <summary>A double precision complex number.</summary>
/// <param name="Re">Real part.</param>
/// <param name="Im">Imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Complex(double Re, double Im);

/// <summary>A single precision complex number.</summary>
/// <param name="Re">Real part.</param>
/// <param name="Im">Imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Complex32(float Re, float Im);

/// <summary>The kind of an error of the C library.</summary>
public enum LindbladErrorKind
{
    /// <summary>An input is outside its range or has the wrong size.</summary>
    InvalidInput = 1,

    /// <summary>The result has no value.</summary>
    NoValue = 2,

    /// <summary>A required pointer is null.</summary>
    NullPointer = 3,

    /// <summary>The native code stopped with an internal failure.</summary>
    Panic = 4,

    /// <summary>The native code gave a kind that this version does not know.</summary>
    UnknownError = 5,
}

/// <summary>The C error detail, in the layout of the C library.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    internal int Code;
    internal uint Set;
    internal ulong Expected;
    internal ulong Found;
    internal ulong Index;
    internal double ExpectedValue;
    internal double FoundValue;
    internal fixed byte Field[32];
    internal fixed byte Reason[128];
}

/// <summary>Thrown when the C library rejects a call. It carries the fields of the C error detail.</summary>
public sealed class LindbladException : Exception
{
    /// <summary>Initializes the exception from the fields of the C error detail.</summary>
    internal LindbladException(LindbladErrorKind kind, int code, uint set, ulong expected, ulong found, ulong index,
        double expectedValue, double foundValue, string field, string reason)
        : base($"{kind}: {(field.Length == 0 ? "(no field)" : field)}: {reason}")
    {
        Kind = kind;
        Code = code;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public LindbladErrorKind Kind { get; }

    /// <summary>The raw code field of the C detail (the kind in the low byte, the argument position above it).</summary>
    public int Code { get; }

    /// <summary>Bits 1, 2, 4, 8 and 16 mark which of the numeric fields are present.</summary>
    public uint Set { get; }

    /// <summary>The expected count, when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>The found count, when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>The index of the entry, when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>The expected value, when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>The found value, when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }

    /// <summary>The name of the field or argument at fault; empty when there is none.</summary>
    public string Field { get; }

    /// <summary>The explanation of the error.</summary>
    public string Reason { get; }
}
