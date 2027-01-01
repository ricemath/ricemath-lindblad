package com.ricemath.lindblad;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Parameter;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Replays the independent native transport used by the other bindings. */
public final class ReplayTest {
    private ReplayTest() {}

    static void require(boolean condition, Object message) {
        if (!condition) throw new AssertionError(message);
    }

    static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }

    static Method method(String name, boolean single) {
        return Arrays.stream(Lindblad.class.getDeclaredMethods())
                .filter(m -> m.getName().equals(camel(name)))
                .filter(m -> Arrays.stream(m.getParameterTypes()).anyMatch(t ->
                        t == float[].class || t == float.class || t == Lindblad.Complex32.class) == single)
                .findFirst().orElseThrow(() -> new AssertionError(name + " " + single));
    }

    static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_lindblad.h"));
        var declarations = Pattern.compile("(rm_lindblad_(\\w+))\\(([^;]*)\\);").matcher(header);
        Set<String> seen = new HashSet<>();
        String readme = Files.readString(Path.of("java/README.md"));
        while (declarations.find()) {
            String symbol = declarations.group(1);
            String name = declarations.group(2);
            // The number forms of this language come with their own task.
            if (name.endsWith("_ratio") || name.endsWith("_i64")) {
                String plain = name.substring(0, name.lastIndexOf('_'));
                require(header.contains("rm_lindblad_" + plain + "("), symbol);
                method(plain, false);
                continue;
            }
            boolean single = name.endsWith("_f32");
            String base = single ? name.substring(0, name.length() - 4) : name;
            Method javaMethod = method(base, single);
            List<Class<?>> expected = new ArrayList<>();
            String parameters = declarations.group(3);
            for (String p : parameters.split(", ")) {
                String field = p.substring(p.lastIndexOf(' ') + 1);
                if (p.equals("void") || field.endsWith("_len") || field.equals("detail")) continue;
                if (p.contains("*")) {
                    if (parameters.contains(field + "_len")) expected.add(single ? float[].class : double[].class);
                    // An uncounted output pointer becomes the return value.
                } else if (p.startsWith("size_t")) expected.add(long.class);
                else if (p.startsWith("int32_t")) expected.add(int.class);
                else if (p.startsWith("RmLindbladComplex")) expected.add(single ? Lindblad.Complex32.class : Lindblad.Complex.class);
                else expected.add(single ? float.class : double.class);
            }
            require(Arrays.equals(javaMethod.getParameterTypes(), expected.toArray(Class<?>[]::new)), symbol);
            require(readme.contains("`" + javaMethod.getName() + "("), "undocumented " + symbol);
            require(seen.add(symbol), "duplicate " + symbol);
        }
        require(seen.size() == 85, "header coverage count: " + seen.size());
        System.out.println("Java coverage: " + seen.size() + " C functions");
    }

    static final class Reader {
        private final double[] data;
        private final boolean single;
        private int offset;
        Reader(String encoded, boolean single) {
            data = bits(encoded);
            this.single = single;
        }
        double number() { return data[offset++]; }
        int count() { return Math.toIntExact((long) number()); }
        Object take(int count) {
            require(count >= 0 && offset + count <= data.length, "input bounds");
            double[] out = Arrays.copyOfRange(data, offset, offset + count);
            offset += count;
            return single ? floats(out) : out;
        }
        Object value(char kind) {
            return switch (kind) {
                case 'i' -> Long.valueOf(count());
                case 'r' -> real(number(), single);
                case 'c' -> take(2 * count());
                case 'v', 'u' -> take(data.length - offset);
                case 'z' -> single ? new Lindblad.Complex32((float) number(), (float) number())
                        : new Lindblad.Complex(number(), number());
                default -> throw new AssertionError(kind);
            };
        }
    }

    static Object real(double value, boolean single) {
        if (single) return Float.valueOf((float) value);
        return Double.valueOf(value);
    }

    static float[] floats(double[] values) {
        float[] out = new float[values.length];
        for (int i = 0; i < out.length; i++) out[i] = (float) values[i];
        return out;
    }

    static double[] bits(String encoded) {
        if (encoded.equals("-")) return new double[0];
        return Arrays.stream(encoded.split(";")).mapToDouble(word ->
                Double.longBitsToDouble(Long.parseUnsignedLong(word, 16))).toArray();
    }

    static String layout(String name) {
        return switch (name) {
            case "complex_expm" -> "icr";
            case "lindblad_rhs", "jump_probabilities" -> "mv";
            case "liouvillian", "effective_hamiltonian", "steady_state" -> "m";
            case "evolve_adaptive" -> "mcrr";
            case "normalize_ket", "trace_of", "hermiticity_defect", "purity_of",
                    "hermitian_eigenvalues", "von_neumann_entropy", "hermitian_eigensystem" -> "iv";
            case "apply_jump" -> "miv";
            case "expectation", "trace_distance", "state_fidelity" -> "icv";
            case "destroy", "create", "number_operator", "spin_z", "spin_raise",
                    "spin_lower", "spin_x", "spin_y" -> "i";
            case "thermal_state" -> "ir";
            case "coherent_ket" -> "iz";
            case "propagator" -> "mr";
            case "evolve_exact", "no_jump_evolve" -> "mcr";
            case "two_time_correlation" -> "mcccr";
            case "correlation_series" -> "mcccri";
            case "evolve_rk4" -> "mcri";
            case "evolve_rk4_driven" -> "mcrcri";
            case "jump_trajectory" -> "mcru";
            case "qubit_relaxation" -> "rrrcr";
            case "qubit_thermal_relaxation" -> "rrrrcr";
            case "driven_qubit_steady_state" -> "rrrr";
            case "bloch_vector" -> "v";
            case "bloch_state" -> "rrr";
            default -> throw new AssertionError(name);
        };
    }

    static Object buffer(boolean single, int count) {
        return single ? new float[count] : new double[count];
    }

    static void append(List<Double> values, Object value) {
        if (value == null) return;
        if (value instanceof Number number) values.add(number.doubleValue());
        else if (value instanceof Lindblad.Complex z) { values.add(z.re()); values.add(z.im()); }
        else if (value instanceof Lindblad.Complex32 z) { values.add((double) z.re()); values.add((double) z.im()); }
        else if (value instanceof double[] array) { for (double v : array) values.add(v); }
        else if (value instanceof float[] array) { for (float v : array) values.add((double) v); }
        else throw new AssertionError(value);
    }

    private static final java.util.concurrent.ConcurrentHashMap<String, List<String[]>> ORACLES =
            new java.util.concurrent.ConcurrentHashMap<>();

    static void oracle(String[] row, String name, List<Double> actual, boolean single) {
        String[] id = row[3].split(":");
        List<String[]> table = ORACLES.computeIfAbsent(id[0], stem -> {
            Path path = Path.of(stem.startsWith("values") ? "tests/fixtures" : "tests/data", stem + ".tsv");
            try {
                return Files.readAllLines(path).stream().filter(line -> !line.isEmpty() && !line.startsWith("#"))
                        .map(line -> line.split("\\t")).toList();
            } catch (java.io.IOException failure) {
                throw new java.io.UncheckedIOException(failure);
            }
        });
        String[] source = table.get(Integer.parseInt(id[1]));
        List<String> header = Arrays.asList(table.getFirst());
        require(source[header.indexOf("function")].equals(name), row[3]);
        // Buffer-error rows use ample replay buffers; BindingTest covers native buffer errors.
        if (!source[header.indexOf("error")].equals("-")) return;
        double[] expected = Arrays.stream(source[header.indexOf("o")].split(";"))
                .mapToDouble(Double::parseDouble).toArray();
        double bound = Double.parseDouble(source[header.indexOf("k")])
                * Math.scalb(1.0, single ? -23 : -52)
                * Double.parseDouble(source[header.indexOf("scale")]);
        int offset = name.equals("evolve_adaptive") ? 1 : 0;
        require(actual.size() - offset >= expected.length, row[3] + " oracle length");
        String x = source[header.indexOf("x")];
        double[] independent = x.equals("-") ? new double[0]
                : Arrays.stream(x.split(";")).mapToDouble(Double::parseDouble).toArray();
        for (int i = 0; i < expected.length; i++) {
            double value = actual.get(i + offset);
            require(Math.abs(value - expected[i]) <= bound, row[3] + " oracle tolerance at " + i);
            if (independent.length > 0) require(Math.abs(value - independent[i])
                    <= bound + Math.abs(independent[i] - expected[i]), row[3] + " independent tolerance at " + i);
        }
    }

    static void replay(String line) throws Exception {
        String[] row = line.split("\t");
        require(row.length == 8 && row[0].equals("R"), "invalid row");
        boolean single = row[1].equals("f32");
        String name = row[3].split(":")[2];
        String layout = layout(name);
        Reader reader = new Reader(row[4], single);
        List<Object> inputs = new ArrayList<>();
        int ratesCount = 0;
        for (char kind : layout.toCharArray()) {
            if (kind == 'm') {
                inputs.add(reader.value('i'));
                inputs.add(reader.value('c'));
                inputs.add(reader.value('c'));
                ratesCount = reader.count();
                inputs.add(reader.take(ratesCount));
            } else inputs.add(reader.value(kind));
        }
        require(reader.offset == reader.data.length, row[3]);
        int d = layout.startsWith("m") || layout.startsWith("i") ? ((Long) inputs.getFirst()).intValue() : 2;
        int n = d >= 1 && d <= (name.equals("complex_expm") ? 256 : 16) ? d * d : 0;
        int count = switch (name) {
            case "liouvillian", "propagator" -> n * n;
            case "bloch_vector" -> 3;
            case "normalize_ket", "apply_jump", "coherent_ket", "no_jump_evolve",
                    "jump_trajectory", "hermitian_eigenvalues" -> Math.min(n, d);
            case "jump_probabilities" -> ratesCount;
            case "correlation_series" -> Math.toIntExact((Long) inputs.removeLast());
            default -> n;
        };
        boolean realOutput = name.equals("bloch_vector") || name.equals("hermitian_eigenvalues")
                || name.equals("jump_probabilities");
        Object out = buffer(single, count * (realOutput ? 1 : 2));
        Object work = buffer(single, 2 * (4 * n * n + 12 * n + 4 * Math.min(d, 256)));
        Object values = buffer(single, Math.min(n, d));
        Object vectors = buffer(single, 2 * n);
        Method method = method(name, single);
        List<Object> args = new ArrayList<>();
        int next = 0;
        boolean hasOut = false;
        for (Parameter parameter : method.getParameters()) {
            switch (parameter.getName()) {
                case "out" -> { args.add(out); hasOut = true; }
                case "work" -> args.add(work);
                case "values" -> args.add(values);
                case "vectors" -> args.add(vectors);
                default -> args.add(inputs.get(next++));
            }
        }
        require(next == inputs.size(), row[3]);
        List<Double> actual = new ArrayList<>();
        try {
            append(actual, method.invoke(null, args.toArray()));
            require(row[6].equals("0"), row[3] + " expected native rejection");
            if (name.equals("hermitian_eigensystem")) { append(actual, values); append(actual, vectors); }
            else if (hasOut) append(actual, out);
        } catch (InvocationTargetException wrapped) {
            if (!(wrapped.getCause() instanceof LindbladException error)) throw wrapped;
            require(error.detail().code() == Integer.parseInt(row[6]), row[3] + ": " + error);
            require((error.field().isEmpty() ? "-" : error.field()).equals(row[7]), row[3] + ": " + error);
            return;
        }
        oracle(row, name, actual, single);
        double[] expected = bits(row[5]);
        require(actual.size() == expected.length, row[3] + " output length " + actual.size() + "/" + expected.length);
        for (int i = 0; i < expected.length; i++) {
            require(Double.doubleToRawLongBits(actual.get(i)) == Double.doubleToRawLongBits(expected[i]),
                    row[3] + " bits differ at " + i + ": " + actual.get(i) + "/" + expected[i]);
        }
    }

    /** Check header coverage, every native row, and four concurrent workers.
     * @param args first argument names the native fixture transport
     * @throws Exception on failed input or native call
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        coverage();
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        String end = lines.removeLast();
        require(end.equals("END " + lines.size()) && !lines.isEmpty(), "transport terminator");
        Set<String> cases = new HashSet<>();
        Set<String> operations = new HashSet<>();
        for (String line : lines) {
            String[] row = line.split("\t");
            require(cases.add(row[3]), "duplicate case");
            operations.add(row[1] + ":" + row[3].split(":")[2]);
            replay(line);
        }
        require(operations.size() == 82, "both precisions of every numerical operation");
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Void>> jobs = new ArrayList<>();
            for (int worker = 0; worker < 4; worker++) jobs.add(() -> {
                for (String line : lines) replay(line);
                return null;
            });
            for (var result : pool.invokeAll(jobs, 45, TimeUnit.SECONDS)) result.get();
        }
        double seconds = (System.nanoTime() - start) / 1e9;
        require(seconds < 60, "Java tests exceed one minute: " + seconds);
        System.out.printf(java.util.Locale.ROOT,
                "Java replay: %d rows, identical bits; 4 threads passed (%.3f s)%n", lines.size(), seconds);
    }
}
