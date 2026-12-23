using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Lindblad;

/// <summary>Dense open quantum systems, with hbar equal to one. Complex arrays hold the real and imaginary parts in turn, in row order.</summary>
public static unsafe partial class LindbladMath
{
    private static readonly nint Dummy = Allocate();

    static LindbladMath() => NativeLoader.Install();

    private static nint Allocate()
    {
        void* block = NativeMemory.AlignedAlloc(16, 16);
        NativeMemory.Clear(block, 16);
        return (nint)block;
    }

    /// <summary>Replaces the null pointer of an empty span with an aligned non-null pointer.</summary>
    private static T* Ptr<T>(T* pointer)
        where T : unmanaged => pointer != null ? pointer : (T*)Dummy;

    private static void RequireEven(int length, string name)
    {
        if (length % 2 != 0)
        {
            throw new ArgumentException("A complex array needs an even number of elements.", name);
        }
    }

    private static string Text(byte* start, int capacity)
    {
        int length = 0;
        while (length < capacity && start[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(start, length);
    }

    private static void Check(int status, in NativeDetail detail)
    {
        if (status == 0)
        {
            return;
        }

        int low = status & 0xff;
        LindbladErrorKind kind = low is >= 1 and <= 5 ? (LindbladErrorKind)low : LindbladErrorKind.UnknownError;
        string field;
        string reason;
        fixed (NativeDetail* d = &detail)
        {
            field = Text(d->Field, 32);
            reason = Text(d->Reason, 128);
        }

        throw new LindbladException(kind, detail.Code != 0 ? detail.Code : status, detail.Set, detail.Expected,
            detail.Found, detail.Index, detail.ExpectedValue, detail.FoundValue, field, reason);
    }

    /// <summary>Gives the version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8((nint)Native.Version()) ?? string.Empty;

    /// <summary>Runs a function on a thread with a 64 MiB stack. The C library needs at least 16 MiB for large matrices.</summary>
    /// <typeparam name="T">The result type.</typeparam>
    /// <param name="work">The function to run.</param>
    /// <returns>The result of the function.</returns>
    public static T RunOnLargeStack<T>(Func<T> work)
    {
        T result = default!;
        Exception? failure = null;
        var thread = new Thread(
            () =>
            {
                try
                {
                    result = work();
                }
                catch (Exception error)
                {
                    failure = error;
                }
            },
            64 * 1024 * 1024);
        thread.Start();
        thread.Join();
        if (failure is not null)
        {
            System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(failure).Throw();
        }

        return result;
    }
}
