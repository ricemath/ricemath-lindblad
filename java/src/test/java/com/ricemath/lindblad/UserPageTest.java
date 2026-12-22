package com.ricemath.lindblad;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Compiles and runs the complete examples from the Java user page. */
public final class UserPageTest {
    private UserPageTest() {}

    /** Prove the documented programs and their output.
     * @param args unused
     * @throws Exception if compilation or execution fails
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var javaBlocks = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page);
        var outputBlocks = Pattern.compile("```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        Path directory = Files.createTempDirectory(Path.of("target/java"), "page-");
        String classes = System.getProperty("java.class.path");
        for (int example = 0; example < 2; example++) {
            ReplayTest.require(javaBlocks.find() && outputBlocks.find(), "missing page example");
            String name = example == 0 ? "Example" : "ErrorExample";
            String code = javaBlocks.group(1);
            if (example == 1) code = "import com.ricemath.lindblad.Lindblad;\npublic class ErrorExample {\n"
                    + "public static void main(String[] args) {\n" + code + "\n}}\n";
            Path source = directory.resolve(name + ".java");
            Files.writeString(source, code);
            ByteArrayOutputStream diagnostics = new ByteArrayOutputStream();
            int status = ToolProvider.getSystemJavaCompiler().run(null, diagnostics, diagnostics,
                    "--release", "22", "-Xlint:all", "-Werror", "-cp", classes, source.toString());
            ReplayTest.require(status == 0, diagnostics.toString(StandardCharsets.UTF_8));
            Process process = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                    "--enable-native-access=ALL-UNNAMED",
                    "-Dricemath.lindblad.lib=" + System.getProperty("ricemath.lindblad.lib"),
                    "-cp", classes + java.io.File.pathSeparator + directory, name).redirectErrorStream(true).start();
            ReplayTest.require(process.waitFor(10, TimeUnit.SECONDS), "page example timed out");
            String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8).replace("\r\n", "\n");
            ReplayTest.require(process.exitValue() == 0 && output.equals(outputBlocks.group(1)), output);
        }
        System.out.println("Java user page: both programs compile and output matches");
    }
}
