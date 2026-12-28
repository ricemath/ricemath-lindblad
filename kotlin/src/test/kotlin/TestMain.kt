import com.ricemath.lindblad.kotlin.Complex
import com.ricemath.lindblad.kotlin.Complex32
import com.ricemath.lindblad.kotlin.LindbladException
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path

private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/lindblad/kotlin/Wrappers.kt"
private val wrapperClass = Class.forName("com.ricemath.lindblad.kotlin.LindbladKt")

private fun require(condition: Boolean, message: Any) {
    if (!condition) throw AssertionError(message)
}

private fun camel(name: String): String {
    val parts = name.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercase) }
}

/** Return the names of the C functions in the headers, without the prefix. */
private fun headerNames(): List<String> {
    val header = Files.readString(Path.of("capi/include/ricemath_lindblad.h"))
    val names = Regex("rm_lindblad_(\\w+)\\(").findAll(header).map { it.groupValues[1] }.toList()
    require(names.isNotEmpty(), "no function found in the C headers")
    return names
}

private fun skipped(): Set<String> =
    Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotEmpty() && !it.startsWith("#") }
        .map { it.substringBefore('\t').removePrefix("rm_lindblad_") }.toSet()

private fun coverage() {
    val source = Files.readString(Path.of(WRAPPER))
    val missing = skipped()
    val unique = headerNames().map { it.removeSuffix("_f32") }.toSet()
    for (base in unique) {
        require("J.${camel(base)}(" in source || base in missing,
            "no wrapper and no line in kotlin/not-in-this-package.tsv for rm_lindblad_$base")
    }
    println("Kotlin coverage: ${unique.size} operations, both precisions")
}

private fun errors() {
    try {
        com.ricemath.lindblad.kotlin.destroy(d = 0, out = DoubleArray(0))
        throw AssertionError("expected a LindbladException")
    } catch (error: LindbladException) {
        require(error.kind() == com.ricemath.lindblad.kotlin.ErrorKind.INVALID_INPUT, error)
        require(error.field() == "d", error)
        require(error.reason().isNotEmpty(), error)
    }
    val out = com.ricemath.lindblad.kotlin.destroy(d = 2L)
    require(out.size == 8, "default out of destroy")
    require(com.ricemath.lindblad.kotlin.version().isNotEmpty(), "version")
    println("Kotlin errors: ok")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    require("<!-- package: in preparation -->" !in text, "page is still in preparation")
    val missing = skipped()
    for (base in headerNames().map { it.removeSuffix("_f32") }.toSet()) {
        require("| `${camel(base)}` |" in text || base in missing, "page has no line for $base")
    }
    println("Kotlin page: every function has a line")
}

// ---- replay of the data of the Java replay test ----

private fun bits(encoded: String): DoubleArray =
    if (encoded == "-") DoubleArray(0)
    else encoded.split(";").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }
        .toDoubleArray()

private fun floats(values: DoubleArray) = FloatArray(values.size) { values[it].toFloat() }

private class Reader(encoded: String, private val single: Boolean) {
    val data = bits(encoded)
    var offset = 0
    fun number(): Double = data[offset++]
    fun count(): Int = Math.toIntExact(number().toLong())
    fun take(count: Int): Any {
        require(count >= 0 && offset + count <= data.size, "input bounds")
        val out = data.copyOfRange(offset, offset + count)
        offset += count
        return if (single) floats(out) else out
    }
    fun value(kind: Char): Any = when (kind) {
        'i' -> count().toLong()
        'r' -> if (single) number().toFloat() else number()
        'c' -> take(2 * count())
        'v', 'u' -> take(data.size - offset)
        'z' -> if (single) Complex32(number().toFloat(), number().toFloat()) else Complex(number(), number())
        else -> throw AssertionError(kind)
    }
}

private fun method(name: String, single: Boolean): Method =
    wrapperClass.declaredMethods
        .filter { it.name == camel(name) && !it.isSynthetic }
        .firstOrNull { m ->
            m.parameterTypes.any { it == FloatArray::class.java || it == Float::class.javaPrimitiveType ||
                it == Complex32::class.java } == single
        } ?: throw AssertionError("$name $single")

private fun layout(name: String): String = when (name) {
    "complex_expm" -> "icr"
    "lindblad_rhs", "jump_probabilities" -> "mv"
    "liouvillian", "effective_hamiltonian", "steady_state" -> "m"
    "evolve_adaptive" -> "mcrr"
    "normalize_ket", "trace_of", "hermiticity_defect", "purity_of",
    "hermitian_eigenvalues", "von_neumann_entropy", "hermitian_eigensystem" -> "iv"
    "apply_jump" -> "miv"
    "expectation", "trace_distance", "state_fidelity" -> "icv"
    "destroy", "create", "number_operator", "spin_z", "spin_raise",
    "spin_lower", "spin_x", "spin_y" -> "i"
    "thermal_state" -> "ir"
    "coherent_ket" -> "iz"
    "propagator" -> "mr"
    "evolve_exact", "no_jump_evolve" -> "mcr"
    "two_time_correlation" -> "mcccr"
    "correlation_series" -> "mcccri"
    "evolve_rk4" -> "mcri"
    "evolve_rk4_driven" -> "mcrcri"
    "jump_trajectory" -> "mcru"
    "qubit_relaxation" -> "rrrcr"
    "qubit_thermal_relaxation" -> "rrrrcr"
    "driven_qubit_steady_state" -> "rrrr"
    "bloch_vector" -> "v"
    "bloch_state" -> "rrr"
    else -> throw AssertionError(name)
}

private fun buffer(single: Boolean, count: Int): Any = if (single) FloatArray(count) else DoubleArray(count)

private fun append(values: MutableList<Double>, value: Any?) {
    when (value) {
        null, Unit -> {}
        is Number -> values.add(value.toDouble())
        is Complex -> { values.add(value.re); values.add(value.im) }
        is Complex32 -> { values.add(value.re.toDouble()); values.add(value.im.toDouble()) }
        is DoubleArray -> value.forEach { values.add(it) }
        is FloatArray -> value.forEach { values.add(it.toDouble()) }
        else -> throw AssertionError(value)
    }
}

private val oracles = HashMap<String, List<List<String>>>()

private fun oracle(row: List<String>, name: String, actual: List<Double>, single: Boolean) {
    val id = row[3].split(":")
    val table = oracles.getOrPut(id[0]) {
        val dir = if (id[0].startsWith("values")) "tests/fixtures" else "tests/data"
        Files.readAllLines(Path.of(dir, id[0] + ".tsv")).filter { it.isNotEmpty() && !it.startsWith("#") }
            .map { it.split("\t") }
    }
    val source = table[id[1].toInt()]
    val header = table[0]
    require(source[header.indexOf("function")] == name, row[3])
    if (source[header.indexOf("error")] != "-") return
    val expected = source[header.indexOf("o")].split(";").map { it.toDouble() }
    val bound = source[header.indexOf("k")].toDouble() * Math.scalb(1.0, if (single) -23 else -52) *
        source[header.indexOf("scale")].toDouble()
    val offset = if (name == "evolve_adaptive") 1 else 0
    require(actual.size - offset >= expected.size, row[3] + " oracle length")
    val x = source[header.indexOf("x")]
    val independent = if (x == "-") emptyList() else x.split(";").map { it.toDouble() }
    for (i in expected.indices) {
        val value = actual[i + offset]
        require(Math.abs(value - expected[i]) <= bound, row[3] + " oracle tolerance at " + i)
        if (independent.isNotEmpty()) require(
            Math.abs(value - independent[i]) <= bound + Math.abs(independent[i] - expected[i]),
            row[3] + " independent tolerance at " + i)
    }
}

private fun replay(line: String) {
    val row = line.split("\t")
    require(row.size == 8 && row[0] == "R", "invalid row")
    val single = row[1] == "f32"
    val name = row[3].split(":")[2]
    val layout = layout(name)
    val reader = Reader(row[4], single)
    val inputs = ArrayList<Any>()
    var ratesCount = 0
    for (kind in layout) {
        if (kind == 'm') {
            inputs.add(reader.value('i')); inputs.add(reader.value('c')); inputs.add(reader.value('c'))
            ratesCount = reader.count()
            inputs.add(reader.take(ratesCount))
        } else inputs.add(reader.value(kind))
    }
    require(reader.offset == reader.data.size, row[3])
    val d = if (layout.startsWith("m") || layout.startsWith("i")) (inputs[0] as Long).toInt() else 2
    val n = if (d >= 1 && d <= (if (name == "complex_expm") 256 else 16)) d * d else 0
    val count = when (name) {
        "liouvillian", "propagator" -> n * n
        "bloch_vector" -> 3
        "normalize_ket", "apply_jump", "coherent_ket", "no_jump_evolve",
        "jump_trajectory", "hermitian_eigenvalues" -> minOf(n, d)
        "jump_probabilities" -> ratesCount
        "correlation_series" -> Math.toIntExact(inputs.removeAt(inputs.size - 1) as Long)
        else -> n
    }
    val realOutput = name == "bloch_vector" || name == "hermitian_eigenvalues" || name == "jump_probabilities"
    val out = buffer(single, count * (if (realOutput) 1 else 2))
    val work = buffer(single, 2 * (4 * n * n + 12 * n + 4 * minOf(d, 256)))
    val values = buffer(single, minOf(n, d))
    val vectors = buffer(single, 2 * n)
    val m = method(name, single)
    val args = ArrayList<Any?>()
    var next = 0
    var hasOut = false
    for (p in m.parameters) {
        when (p.name) {
            "out" -> { args.add(out); hasOut = true }
            "work" -> args.add(work)
            "values" -> args.add(values)
            "vectors" -> args.add(vectors)
            else -> args.add(inputs[next++])
        }
    }
    require(next == inputs.size, row[3])
    val actual = ArrayList<Double>()
    try {
        val result = m.invoke(null, *args.toTypedArray())
        require(row[6] == "0", row[3] + " expected native rejection")
        if (result !== out) append(actual, result)
        if (name == "hermitian_eigensystem") { append(actual, values); append(actual, vectors) }
        else if (hasOut) append(actual, out)
    } catch (wrapped: InvocationTargetException) {
        val error = wrapped.cause as? LindbladException ?: throw wrapped
        require(error.detail().code() == row[6].toInt(), row[3] + ": " + error)
        require((if (error.field().isEmpty()) "-" else error.field()) == row[7], row[3] + ": " + error)
        return
    }
    oracle(row, name, actual, single)
    val expected = bits(row[5])
    require(actual.size == expected.size, row[3] + " output length " + actual.size + "/" + expected.size)
    for (i in expected.indices) {
        require(java.lang.Double.doubleToRawLongBits(actual[i]) == java.lang.Double.doubleToRawLongBits(expected[i]),
            row[3] + " bits differ at " + i + ": " + actual[i] + "/" + expected[i])
    }
}

private fun replayAll(file: String) {
    val start = System.nanoTime()
    val lines = Files.readAllLines(Path.of(file)).toMutableList()
    val end = lines.removeAt(lines.size - 1)
    require(end == "END ${lines.size}" && lines.isNotEmpty(), "transport terminator")
    val seen = HashSet<String>()
    val operations = HashSet<String>()
    for (line in lines) {
        val row = line.split("\t")
        require(seen.add(row[3]), "duplicate case")
        operations.add(row[3].split(":")[2])
        replay(line)
    }
    val skip = skipped()
    for (base in headerNames().map { it.removeSuffix("_f32") }.toSet()) {
        if (base !in operations) {
            val why = if (base in skip) "not in this package" else "the replay data has no row for it"
            println("Kotlin replay: no replay data for $base: $why")
        }
    }
    val seconds = (System.nanoTime() - start) / 1e9
    require(seconds < 60, "Kotlin replay exceeds one minute: $seconds")
    println("Kotlin replay: ${lines.size} rows, identical bits, oracle tolerances held ($seconds s)")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replayAll(args.getOrNull(1) ?: throw AssertionError("replay needs the data file"))
        "errors" -> errors()
        "page" -> page()
        else -> throw AssertionError("unknown test: ${args.firstOrNull()}")
    }
}
