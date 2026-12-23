using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.Lindblad.Tests;

/// <summary>Replays the native transport rows used by the other bindings and compares them with the oracle tables.</summary>
internal static class Replay
{
    private static readonly System.Collections.Concurrent.ConcurrentDictionary<string, List<string[]>> Oracles = new();

    internal static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(part => char.ToUpperInvariant(part[0]) + part[1..]));

    private static bool IsSingle(Type type) =>
        type == typeof(float) || type == typeof(Complex32) || (type.IsGenericType && type.GetGenericArguments()[0] == typeof(float));

    internal static MethodInfo Method(string name, bool single) =>
        typeof(LindbladMath).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Where(m => m.Name == Pascal(name))
            .First(m => m.GetParameters().Any(p => IsSingle(p.ParameterType)) == single);

    private static double[] Bits(string encoded) =>
        encoded == "-"
            ? Array.Empty<double>()
            : encoded.Split(';').Select(w => BitConverter.Int64BitsToDouble((long)ulong.Parse(w, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();

    private sealed class Reader(string encoded, bool single)
    {
        internal readonly double[] Data = Bits(encoded);
        internal int Offset;

        internal double Number() => Data[Offset++];

        internal int Count() => checked((int)(long)Number());

        internal object Take(int count)
        {
            Check.Require(count >= 0 && Offset + count <= Data.Length, "input bounds");
            double[] part = Data[Offset..(Offset + count)];
            Offset += count;
            return single ? part.Select(v => (float)v).ToArray() : part;
        }

        internal object Value(char kind) => kind switch
        {
            'i' => (long)Count(),
            'r' => single ? (object)(float)Number() : Number(),
            'c' => Take(2 * Count()),
            'v' or 'u' => Take(Data.Length - Offset),
            'z' => single ? new Complex32((float)Number(), (float)Number()) : new Complex(Number(), Number()),
            _ => throw new InvalidOperationException(kind.ToString()),
        };
    }

    private static string Layout(string name) => name switch
    {
        "complex_expm" => "icr",
        "lindblad_rhs" or "jump_probabilities" => "mv",
        "liouvillian" or "effective_hamiltonian" or "steady_state" => "m",
        "evolve_adaptive" => "mcrr",
        "normalize_ket" or "trace_of" or "hermiticity_defect" or "purity_of" or "hermitian_eigenvalues"
            or "von_neumann_entropy" or "hermitian_eigensystem" => "iv",
        "apply_jump" => "miv",
        "expectation" or "trace_distance" or "state_fidelity" => "icv",
        "destroy" or "create" or "number_operator" or "spin_z" or "spin_raise" or "spin_lower" or "spin_x" or "spin_y" => "i",
        "thermal_state" => "ir",
        "coherent_ket" => "iz",
        "propagator" => "mr",
        "evolve_exact" or "no_jump_evolve" => "mcr",
        "two_time_correlation" => "mcccr",
        "correlation_series" => "mcccri",
        "evolve_rk4" => "mcri",
        "evolve_rk4_driven" => "mcrcri",
        "jump_trajectory" => "mcru",
        "qubit_relaxation" => "rrrcr",
        "qubit_thermal_relaxation" => "rrrrcr",
        "driven_qubit_steady_state" => "rrrr",
        "bloch_vector" => "v",
        "bloch_state" => "rrr",
        _ => throw new InvalidOperationException(name),
    };

    private static void Append(List<double> values, object? value)
    {
        switch (value)
        {
            case null: break;
            case double d: values.Add(d); break;
            case float f: values.Add(f); break;
            case long l: values.Add(l); break;
            case Complex z: values.Add(z.Re); values.Add(z.Im); break;
            case Complex32 z: values.Add(z.Re); values.Add(z.Im); break;
            case double[] a: values.AddRange(a); break;
            case float[] a: values.AddRange(a.Select(v => (double)v)); break;
            default: throw new InvalidOperationException(value.ToString());
        }
    }

    private static void Oracle(string[] row, string name, List<double> actual, bool single)
    {
        string[] id = row[3].Split(':');
        List<string[]> table = Oracles.GetOrAdd(id[0], stem =>
            File.ReadAllLines(Path.Combine(stem.StartsWith("values", StringComparison.Ordinal) ? "tests/fixtures" : "tests/data", stem + ".tsv"))
                .Where(l => l.Length > 0 && !l.StartsWith('#')).Select(l => l.Split('\t')).ToList());
        string[] source = table[int.Parse(id[1], CultureInfo.InvariantCulture)];
        var header = table[0].ToList();
        Check.Require(source[header.IndexOf("function")] == name, row[3]);
        if (source[header.IndexOf("error")] != "-")
        {
            return;
        }

        double Parse(string s) => double.Parse(s, CultureInfo.InvariantCulture);
        double[] expected = source[header.IndexOf("o")].Split(';').Select(Parse).ToArray();
        double bound = Parse(source[header.IndexOf("k")]) * Math.ScaleB(1.0, single ? -23 : -52) * Parse(source[header.IndexOf("scale")]);
        int offset = name == "evolve_adaptive" ? 1 : 0;
        Check.Require(actual.Count - offset >= expected.Length, row[3] + " oracle length");
        string x = source[header.IndexOf("x")];
        double[] independent = x == "-" ? Array.Empty<double>() : x.Split(';').Select(Parse).ToArray();
        for (int i = 0; i < expected.Length; i++)
        {
            double value = actual[i + offset];
            Check.Require(Math.Abs(value - expected[i]) <= bound, row[3] + " oracle tolerance at " + i);
            if (independent.Length > 0)
            {
                Check.Require(Math.Abs(value - independent[i]) <= bound + Math.Abs(independent[i] - expected[i]), row[3] + " independent tolerance at " + i);
            }
        }
    }

    private static object Buffer(bool single, int count) => single ? new float[count] : new double[count];

    internal static void Row(string line)
    {
        string[] row = line.Split('\t');
        Check.Require(row.Length == 8 && row[0] == "R", "invalid row");
        bool single = row[1] == "f32";
        string name = row[3].Split(':')[2];
        string layout = Layout(name);
        var reader = new Reader(row[4], single);
        var inputs = new List<object>();
        int ratesCount = 0;
        foreach (char kind in layout)
        {
            if (kind == 'm')
            {
                inputs.Add(reader.Value('i'));
                inputs.Add(reader.Value('c'));
                inputs.Add(reader.Value('c'));
                ratesCount = reader.Count();
                inputs.Add(reader.Take(ratesCount));
            }
            else
            {
                inputs.Add(reader.Value(kind));
            }
        }

        Check.Require(reader.Offset == reader.Data.Length, row[3]);
        int d = layout[0] is 'm' or 'i' ? (int)(long)inputs[0] : 2;
        int n = d >= 1 && d <= (name == "complex_expm" ? 256 : 16) ? d * d : 0;
        int count;
        switch (name)
        {
            case "liouvillian" or "propagator": count = n * n; break;
            case "bloch_vector": count = 3; break;
            case "normalize_ket" or "apply_jump" or "coherent_ket" or "no_jump_evolve" or "jump_trajectory" or "hermitian_eigenvalues":
                count = Math.Min(n, d); break;
            case "jump_probabilities": count = ratesCount; break;
            case "correlation_series":
                count = checked((int)(long)inputs[^1]);
                inputs.RemoveAt(inputs.Count - 1);
                break;
            default: count = n; break;
        }

        bool realOutput = name is "bloch_vector" or "hermitian_eigenvalues" or "jump_probabilities";
        object output = Buffer(single, count * (realOutput ? 1 : 2));
        object work = Buffer(single, 2 * ((4 * n * n) + (12 * n) + (4 * Math.Min(d, 256))));
        object values = Buffer(single, Math.Min(n, d));
        object vectors = Buffer(single, 2 * n);
        MethodInfo method = Method(name, single);
        var args = new List<object?>();
        int next = 0;
        bool hasOut = false;
        foreach (ParameterInfo p in method.GetParameters())
        {
            switch (p.Name)
            {
                case "output": args.Add(output); hasOut = true; break;
                case "work": args.Add(work); break;
                case "values": args.Add(values); break;
                case "vectors": args.Add(vectors); break;
                default: args.Add(inputs[next++]); break;
            }
        }

        Check.Require(next == inputs.Count, row[3]);
        var actual = new List<double>();
        try
        {
            Append(actual, Dispatch.Run(name, single, args.ToArray()));
            Check.Require(row[6] == "0", row[3] + " expected native rejection");
            if (name == "hermitian_eigensystem")
            {
                Append(actual, values);
                Append(actual, vectors);
            }
            else if (hasOut)
            {
                Append(actual, output);
            }
        }
        catch (LindbladException error)
        {
            Check.Require(error.Code == int.Parse(row[6], CultureInfo.InvariantCulture), row[3] + ": " + error.Message);
            Check.Require((error.Field.Length == 0 ? "-" : error.Field) == row[7], row[3] + ": " + error.Message);
            return;
        }

        Oracle(row, name, actual, single);
        double[] expected = Bits(row[5]);
        Check.Require(actual.Count == expected.Length, row[3] + " output length " + actual.Count + "/" + expected.Length);
        for (int i = 0; i < expected.Length; i++)
        {
            Check.Require(BitConverter.DoubleToInt64Bits(actual[i]) == BitConverter.DoubleToInt64Bits(expected[i]),
                row[3] + " bits differ at " + i + ": " + actual[i] + "/" + expected[i]);
        }
    }

    internal static void Run(string transport)
    {
        var lines = File.ReadAllLines(transport).ToList();
        string end = lines[^1];
        lines.RemoveAt(lines.Count - 1);
        Check.Require(end == "END " + lines.Count && lines.Count > 0, "transport terminator");
        var cases = new HashSet<string>();
        var operations = new HashSet<string>();
        foreach (string line in lines)
        {
            string[] row = line.Split('\t');
            Check.Require(cases.Add(row[3]), "duplicate case");
            operations.Add(row[1] + ":" + row[3].Split(':')[2]);
            Row(line);
        }

        Check.Require(operations.Count == 82, "both precisions of every numerical operation: " + operations.Count);
        var failures = new List<Exception>();
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            try
            {
                foreach (string line in lines)
                {
                    Row(line);
                }
            }
            catch (Exception error)
            {
                lock (failures)
                {
                    failures.Add(error);
                }
            }
        }, 64 * 1024 * 1024)).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        if (failures.Count > 0)
        {
            throw new AggregateException(failures);
        }

        Console.WriteLine($"C# replay: {lines.Count} rows, identical bits; 4 threads passed");
    }
}
