using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Lindblad;

/// <summary>Finds the C library: the file named by RICEMATH_LINDBLAD_LIB, then the library of the package, then the system search.</summary>
public static class NativeLoader
{
    /// <summary>The name of the environment variable that names the C library file.</summary>
    public const string Variable = "RICEMATH_LINDBLAD_LIB";

    /// <summary>Gives the file name of the C library on this system.</summary>
    public static string ExpectedFileName =>
        OperatingSystem.IsWindows() ? "ricemath_lindblad_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_lindblad_capi.dylib"
        : "libricemath_lindblad_capi.so";

    private static readonly object Gate = new();
    private static bool installed;

    internal static void Install()
    {
        lock (Gate)
        {
            if (!installed)
            {
                NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
                installed = true;
            }
        }
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return 0;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out nint named))
            {
                return named;
            }

            throw new DllNotFoundException($"{Variable} names {file}, which cannot be loaded. Expected a file named {ExpectedFileName}.");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string[] folders = { AppContext.BaseDirectory, Path.GetDirectoryName(assembly.Location) ?? string.Empty };
        foreach (string folder in folders)
        {
            foreach (string candidate in new[]
            {
                Path.Combine(folder, "runtimes", rid, "native", ExpectedFileName),
                Path.Combine(folder, ExpectedFileName),
            })
            {
                if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint packaged))
                {
                    return packaged;
                }
            }
        }

        if (NativeLibrary.TryLoad(ExpectedFileName, assembly, path, out nint system))
        {
            return system;
        }

        throw new DllNotFoundException(
            $"The C library was not found. Set {Variable} to the full path of {ExpectedFileName}, or put that file next to the application.");
    }
}
