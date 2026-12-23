package com.ricemath.lindblad;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.concurrent.ConcurrentHashMap;

/** Per-call native storage and ABI marshalling. */
final class NativeCall implements AutoCloseable {
    private static final Linker LINKER = Linker.nativeLinker();
    static final MemoryLayout SIZE = LINKER.canonicalLayouts().get("size_t");
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private final Arena arena = Arena.ofConfined();
    private final boolean single;
    private final List<Runnable> copyBack = new ArrayList<>();
    private final MemorySegment error = arena.allocate(208, 8);

    private static final class Library {
        private static final SymbolLookup LOOKUP = load();

        // Loading a native library is the intentional FFM boundary.
        @SuppressWarnings("restricted")
        private static SymbolLookup load() {
            String filename = System.mapLibraryName("ricemath_lindblad_capi");
            String property = System.getProperty("ricemath.lindblad.lib");
            String environment = System.getenv("RICEMATH_LINDBLAD_LIB");
            String selected = property != null && !property.isBlank() ? property : environment;
            try {
                if (selected != null && !selected.isBlank()) {
                    return SymbolLookup.libraryLookup(Path.of(selected).toAbsolutePath(), Arena.global());
                }
                String resource;
                try {
                    resource = resourceName(System.getProperty("os.name"),
                            System.getProperty("os.arch"), filename);
                } catch (UnsatisfiedLinkError unknown) {
                    resource = null;
                }
                try (InputStream stream = resource == null ? null
                        : NativeCall.class.getResourceAsStream(resource)) {
                    if (stream != null) {
                        Path folder = Files.createTempDirectory("ricemath-lindblad-");
                        Path extracted = folder.resolve(filename);
                        Files.copy(stream, extracted);
                        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                            extracted.toFile().delete();
                            folder.toFile().delete();
                        }));
                        return SymbolLookup.libraryLookup(extracted, Arena.global());
                    }
                }
                for (String directory : System.getProperty("java.library.path", "").split(
                        java.util.regex.Pattern.quote(System.getProperty("path.separator")))) {
                    Path candidate = Path.of(directory, filename);
                    if (Files.isRegularFile(candidate)) {
                        return SymbolLookup.libraryLookup(candidate.toAbsolutePath(), Arena.global());
                    }
                }
                return SymbolLookup.libraryLookup(filename, Arena.global());
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError failure) {
                UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + filename
                        + " for platform " + platformName(System.getProperty("os.name"),
                                System.getProperty("os.arch")) + "; set -Dricemath.lindblad.lib=/path/to/" + filename
                        + " or RICEMATH_LINDBLAD_LIB (selected: " + selected + ")");
                error.initCause(failure);
                throw error;
            }
        }
    }

    /** Normalised platform name, such as linux-x86_64, or the raw names when unknown. */
    static String platformName(String osName, String osArch) {
        String name = osName == null ? "" : osName.toLowerCase(java.util.Locale.ROOT);
        String os = name.contains("linux") ? "linux" : name.contains("mac") || name.contains("darwin")
                ? "macos" : name.contains("windows") ? "windows" : null;
        String machine = osArch == null ? "" : osArch.toLowerCase(java.util.Locale.ROOT);
        String arch = machine.equals("amd64") || machine.equals("x86_64") ? "x86_64"
                : machine.equals("aarch64") || machine.equals("arm64") ? "aarch64" : null;
        return os == null || arch == null ? osName + "-" + osArch : os + "-" + arch;
    }

    /** Jar entry of the library for a platform; throws for a platform the loader does not know. */
    static String resourceName(String osName, String osArch, String filename) {
        String platform = platformName(osName, osArch);
        if (!java.util.List.of("linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-aarch64",
                "windows-x86_64", "windows-aarch64").contains(platform)) {
            throw new UnsatisfiedLinkError("Platform " + platform + " is not supported by the jar;"
                    + " set -Dricemath.lindblad.lib=/path/to/" + filename + " or RICEMATH_LINDBLAD_LIB");
        }
        return "/native/" + platform + "/" + filename;
    }

    NativeCall(boolean single) { this.single = single; }
    MemorySegment detail() { return error; }
    MemoryLayout realLayout() { return single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE; }
    MemoryLayout complexLayout() { return MemoryLayout.structLayout(realLayout(), realLayout()); }
    MemorySegment allocate(MemoryLayout layout) { return arena.allocate(layout); }

    Object size(long value) {
        if (SIZE.byteSize() == 4) {
            if (value < 0 || value > 0xffff_ffffL) throw new IllegalArgumentException("size_t overflow");
            return Integer.valueOf((int) value);
        }
        if (value < 0) throw new IllegalArgumentException("negative size_t");
        return Long.valueOf(value);
    }

    long readSize(MemorySegment segment) {
        return SIZE.byteSize() == 4 ? Integer.toUnsignedLong(segment.get(ValueLayout.JAVA_INT, 0))
                : segment.get(ValueLayout.JAVA_LONG, 0);
    }

    double readReal(MemorySegment segment) {
        return single ? segment.get(ValueLayout.JAVA_FLOAT, 0) : segment.get(ValueLayout.JAVA_DOUBLE, 0);
    }

    Lindblad.Complex complex(MemorySegment segment) {
        return new Lindblad.Complex(segment.get(ValueLayout.JAVA_DOUBLE, 0),
                segment.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    Lindblad.Complex32 complex32(MemorySegment segment) {
        return new Lindblad.Complex32(segment.get(ValueLayout.JAVA_FLOAT, 0),
                segment.get(ValueLayout.JAVA_FLOAT, 4));
    }

    MemorySegment value(double re, double im) {
        MemorySegment segment = allocate(complexLayout());
        if (single) {
            segment.set(ValueLayout.JAVA_FLOAT, 0, (float) re);
            segment.set(ValueLayout.JAVA_FLOAT, 4, (float) im);
        } else {
            segment.set(ValueLayout.JAVA_DOUBLE, 0, re);
            segment.set(ValueLayout.JAVA_DOUBLE, 8, im);
        }
        return segment;
    }

    MemorySegment array(double[] values, boolean output, boolean complex) {
        Objects.requireNonNull(values, "array");
        if (complex && values.length % 2 != 0) throw new IllegalArgumentException("odd complex array length");
        MemorySegment segment = arena.allocate(Math.max(8L, 8L * values.length), 8);
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_DOUBLE, 0, values.length);
        if (output) copyBack.add(() -> MemorySegment.copy(segment, ValueLayout.JAVA_DOUBLE, 0,
                values, 0, values.length));
        return segment;
    }

    MemorySegment array(float[] values, boolean output, boolean complex) {
        Objects.requireNonNull(values, "array");
        if (complex && values.length % 2 != 0) throw new IllegalArgumentException("odd complex array length");
        MemorySegment segment = arena.allocate(Math.max(4L, 4L * values.length), 4);
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_FLOAT, 0, values.length);
        if (output) copyBack.add(() -> MemorySegment.copy(segment, ValueLayout.JAVA_FLOAT, 0,
                values, 0, values.length));
        return segment;
    }

    void invoke(String name, String signature, Object... arguments) {
        MemoryLayout[] parameters = new MemoryLayout[signature.length()];
        for (int i = 0; i < parameters.length; i++) {
            parameters[i] = switch (signature.charAt(i)) {
                case 'p' -> ValueLayout.ADDRESS;
                case 's' -> SIZE;
                case 'r' -> realLayout();
                case 'z' -> complexLayout();
                default -> throw new AssertionError(signature);
            };
        }
        int status = (int) call(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, parameters), arguments);
        if (status != 0) {
            throw new LindbladException(new LindbladException.Detail(
                    error.get(ValueLayout.JAVA_INT, 0), error.get(ValueLayout.JAVA_INT, 4),
                    error.get(ValueLayout.JAVA_LONG, 8), error.get(ValueLayout.JAVA_LONG, 16),
                    error.get(ValueLayout.JAVA_LONG, 24), error.get(ValueLayout.JAVA_DOUBLE, 32),
                    error.get(ValueLayout.JAVA_DOUBLE, 40), error.asSlice(48, 32).getString(0),
                    error.asSlice(80, 128).getString(0)));
        }
        copyBack.forEach(Runnable::run);
    }

    static int integer(String name, int code) {
        return (int) call(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT), code);
    }

    // The header guarantees a static NUL-terminated string at this address.
    @SuppressWarnings("restricted")
    static String text(String name, Object... args) {
        MemoryLayout[] parameters = args.length == 0 ? new MemoryLayout[0]
                : new MemoryLayout[] { ValueLayout.JAVA_INT };
        MemorySegment pointer = (MemorySegment) call(name,
                FunctionDescriptor.of(ValueLayout.ADDRESS, parameters), args);
        // The C header guarantees these static result strings are NUL terminated.
        return pointer.reinterpret(1024).getString(0);
    }

    // Descriptors are derived from the checked C declarations.
    @SuppressWarnings("restricted")
    private static Object call(String name, FunctionDescriptor descriptor, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
                Library.LOOKUP.find(key).orElseThrow(() -> new UnsatisfiedLinkError(key)), descriptor));
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error failure) {
            throw failure;
        } catch (Throwable failure) {
            throw new AssertionError("native invocation failed: " + name, failure);
        }
    }

    @Override public void close() { arena.close(); }
}
