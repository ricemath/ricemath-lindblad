using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.Lindblad.Tests;

internal static class Program
{
    private static readonly string[] NotCalledThisWay = { "rm_lindblad_error_kind", "rm_lindblad_error_kind_name" };

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--child")
        {
            try
            {
                Console.WriteLine(LindbladMath.Version());
                return 0;
            }
            catch (Exception error)
            {
                Console.Error.WriteLine(error.Message);
                return 3;
            }
        }

        var watch = Stopwatch.StartNew();
        int code = 0;
        try
        {
            LindbladMath.RunOnLargeStack(() =>
            {
                Coverage();
                Errors();
                Example();
                Loader();
                Replay.Run(args[0]);
                return 0;
            });
            Check.Require(watch.Elapsed.TotalSeconds < 60, "C# tests exceed one minute");
            Console.WriteLine($"C# tests passed ({watch.Elapsed.TotalSeconds:F3} s)");
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("C# tests FAILED: " + error);
            code = 1;
        }

        return code;
    }

    private static string Readme() => File.ReadAllText("csharp/README.md");

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_lindblad.h");
        string readme = Readme();
        var seen = new HashSet<string>();
        foreach (Match m in Regex.Matches(header, @"(rm_lindblad_(\w+))\(([^;]*)\);"))
        {
            string symbol = m.Groups[1].Value;
            string name = m.Groups[2].Value;
            Check.Require(seen.Add(symbol), "duplicate " + symbol);
            if (name == "version")
            {
                Check.Require(typeof(LindbladMath).GetMethod("Version") is not null, symbol);
                continue;
            }

            if (NotCalledThisWay.Contains(symbol))
            {
                Check.Require(Regex.IsMatch(readme, "`" + symbol + "`[^\n]*Reason:"), "no reason in csharp/README.md for " + symbol);
                continue;
            }

            // The number forms of this language come with their own task.
            if (name.EndsWith("_ratio", StringComparison.Ordinal) || name.EndsWith("_i64", StringComparison.Ordinal))
            {
                string plain = name[..name.LastIndexOf('_')];
                Check.Require(header.Contains("rm_lindblad_" + plain + "(", StringComparison.Ordinal), symbol);
                Replay.Method(plain, false);
                continue;
            }

            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            MethodInfo method = Replay.Method(single ? name[..^4] : name, single);
            Check.Require(readme.Contains("`" + method.Name + "(", StringComparison.Ordinal), "undocumented " + symbol);
            int expected = 0;
            string parameters = m.Groups[3].Value;
            foreach (string p in parameters.Split(", "))
            {
                string field = p[(p.LastIndexOf(' ') + 1)..];
                if (p == "void" || field.EndsWith("_len", StringComparison.Ordinal) || field == "detail")
                {
                    continue;
                }

                if (!p.Contains('*') || parameters.Contains(field + "_len", StringComparison.Ordinal))
                {
                    expected++;
                }
            }

            Check.Require(method.GetParameters().Length == expected, symbol + " parameter count");
        }

        Check.Require(seen.Count == 115, "header coverage count: " + seen.Count);
        Console.WriteLine($"C# coverage: {seen.Count} C functions");
    }

    private static void Errors()
    {
        var error = Assert<LindbladException>(() => LindbladMath.Destroy(17, new double[600]));
        Check.Require(error.Kind == LindbladErrorKind.InvalidInput, "kind " + error.Kind);
        string shown = $"{error.Kind}: {error.Field}: {error.Reason}\n";
        Check.Require(Readme().Contains("```text\n" + shown + "```", StringComparison.Ordinal), "README error output differs: " + shown);
        Check.Require(error.Field == "d" && error.Reason.Length > 0 && (error.Code & 0xff) == 1, error.Message);
        var shortBuffer = Assert<LindbladException>(() => LindbladMath.Destroy(3, new double[2]));
        Check.Require(shortBuffer.Kind == LindbladErrorKind.InvalidInput && shortBuffer.Field == "out", shortBuffer.Message);
        var negative = Assert<LindbladException>(() => LindbladMath.Destroy(-1, new double[8]));
        Check.Require(negative.Kind == LindbladErrorKind.InvalidInput, negative.Message);
        Assert<ArgumentException>(() => LindbladMath.Destroy(2, new double[7]));
        double[] untouched = { 7, 7, 7, 7, 7, 7, 7, 7 };
        Assert<LindbladException>(() => LindbladMath.Destroy(17, untouched));
        Check.Require(untouched.All(v => v == 7), "output changed after a failure");
        Check.Require(LindbladMath.Version().Length > 0, "version");
        Console.WriteLine("C# errors: ok");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T found)
        {
            return found;
        }

        throw new InvalidOperationException("expected " + typeof(T).Name);
    }

    private static void Example()
    {
        string text = ExampleOutput();
        string readme = Readme();
        Check.Require(readme.Contains("```text\n" + text + "```", StringComparison.Ordinal), "README output differs: " + text);
        Console.WriteLine("C# README example: ok");
    }

    internal static string ExampleOutput()
    {
        double[] rho = { 0, 0, 0, 0, 0, 0, 1, 0 };
        double[] relaxed = new double[8];
        LindbladMath.QubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed);
        return string.Create(CultureInfo.InvariantCulture, $"excited population: {relaxed[6]:F6}\npurity: {LindbladMath.PurityOf(2, relaxed):F6}\n");
    }

    private static void Loader()
    {
        string exe = Environment.ProcessPath!;
        string[] prefix = Path.GetFileNameWithoutExtension(exe) == "dotnet" ? new[] { Assembly.GetExecutingAssembly().Location } : Array.Empty<string>();
        (int, string) Child(string? variable)
        {
            var info = new ProcessStartInfo(exe) { RedirectStandardOutput = true, RedirectStandardError = true };
            foreach (string a in prefix.Append("--child"))
            {
                info.ArgumentList.Add(a);
            }

            info.Environment.Remove(NativeLoader.Variable);
            if (variable is not null)
            {
                info.Environment[NativeLoader.Variable] = variable;
            }

            using Process process = Process.Start(info)!;
            string text = process.StandardOutput.ReadToEnd() + process.StandardError.ReadToEnd();
            process.WaitForExit();
            return (process.ExitCode, text);
        }

        string good = Environment.GetEnvironmentVariable(NativeLoader.Variable) ?? string.Empty;
        (int ok, string version) = Child(good.Length > 0 ? good : null);
        Check.Require(ok == 0 && version.Trim().Length > 0, "load with the variable: " + version);
        (int bad, string message) = Child("/nonexistent/" + NativeLoader.ExpectedFileName);
        Check.Require(bad == 3 && message.Contains(NativeLoader.Variable, StringComparison.Ordinal)
            && message.Contains(NativeLoader.ExpectedFileName, StringComparison.Ordinal), "bad variable message: " + message);
        Console.WriteLine("C# loader: ok");
    }
}
