package com.ricemath.lindblad;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Checks loader precedence in fresh JVMs. */
public final class LoaderTest {
    private LoaderTest() {}

    private static void child(String classes, String property, String environment,
                              String libraryPath, boolean success) throws Exception {
        List<String> command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=" + libraryPath));
        if (property != null) command.add("-Dricemath.lindblad.lib=" + property);
        command.addAll(List.of("-cp", classes, LoaderTest.class.getName(), "probe"));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_LINDBLAD_LIB");
        if (environment != null) builder.environment().put("RICEMATH_LINDBLAD_LIB", environment);
        Process process = builder.start();
        ReplayTest.require(process.waitFor(10, TimeUnit.SECONDS), "loader timed out");
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (success) ReplayTest.require(process.exitValue() == 0 && output.startsWith("loaded "), output);
        else ReplayTest.require(process.exitValue() != 0 && output.contains("ricemath.lindblad.lib")
                && output.contains(System.mapLibraryName("ricemath_lindblad_capi")), output);
    }

    /** Check explicit files, packaged files, system lookup and actionable failure.
     * @param args internal probe marker, or no arguments for the test suite
     * @throws Exception on failed loader checks
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            System.out.println("loaded " + Lindblad.version());
            return;
        }
        Path library = Path.of(System.getProperty("ricemath.lindblad.lib")).toAbsolutePath();
        String classes = System.getProperty("java.class.path");
        Path missing = library.resolveSibling("missing-library");
        child(classes, library.toString(), missing.toString(), "", true);
        child(classes, "", library.toString(), "", true);
        child(classes, missing.toString(), library.toString(), library.getParent().toString(), false);
        child(classes, null, null, library.getParent().toString(), true);
        child(classes, null, null, "", false);
        Path packed = Files.createTempFile(Path.of("target/java"), "loader-", ".jar");
        Path root = Path.of(classes);
        try (JarOutputStream jar = new JarOutputStream(Files.newOutputStream(packed));
             var files = Files.walk(root)) {
            for (Path file : files.filter(Files::isRegularFile).toList()) {
                jar.putNextEntry(new JarEntry(root.relativize(file).toString().replace('\\', '/')));
                Files.copy(file, jar);
                jar.closeEntry();
            }
            jar.putNextEntry(new JarEntry("native/" + NativeCall.platformName(
                    System.getProperty("os.name"), System.getProperty("os.arch")) + "/" + library.getFileName()));
            Files.copy(library, jar);
            jar.closeEntry();
        }
        child(packed.toString(), null, null, "", true);
        // Environment selection precedes a packed library.
        child(packed.toString(), null, missing.toString(), "", false);
        try {
            NativeCall.resourceName("Plan9", "riscv64", "x.so");
            ReplayTest.require(false, "unknown platform accepted");
        } catch (UnsatisfiedLinkError expected) {
            ReplayTest.require(expected.getMessage().contains("Plan9-riscv64")
                    && expected.getMessage().contains("ricemath.lindblad.lib"), expected.getMessage());
        }
        ReplayTest.require(NativeCall.resourceName("Mac OS X", "aarch64", "l.dylib")
                .equals("/native/macos-aarch64/l.dylib"), "macos name");
        ReplayTest.require(NativeCall.resourceName("Windows 11", "amd64", "r.dll")
                .equals("/native/windows-x86_64/r.dll"), "windows name");
        System.out.println("Java loader: property, environment, jar, system and missing-library checks passed");
    }
}
