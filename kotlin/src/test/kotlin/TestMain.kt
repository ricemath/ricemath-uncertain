import com.ricemath.uncertain.kotlin.ErrorKind
import com.ricemath.uncertain.kotlin.TextOptions
import com.ricemath.uncertain.kotlin.Uncertain
import com.ricemath.uncertain.kotlin.UncertainException
import java.io.File
import java.util.Locale

private val root = File(System.getProperty("ricemath.repo", "."))

/** A small JSON reader: objects are maps, arrays are lists, numbers are Double. */
private class Json(private val text: String) {
    private var pos = 0

    fun value(): Any? {
        skip()
        return when (val c = text[pos]) {
            '{' -> obj()
            '[' -> arr()
            '"' -> str()
            't' -> { pos += 4; true }
            'f' -> { pos += 5; false }
            'n' -> { pos += 4; null }
            else -> {
                val start = pos
                while (pos < text.length && (text[pos] in "+-.eE" || text[pos].isLetterOrDigit())) pos++
                require(pos > start) { "bad JSON character $c at $pos" }
                text.substring(start, pos).toDouble()
            }
        }
    }

    private fun skip() {
        while (pos < text.length && text[pos].isWhitespace()) pos++
    }

    private fun str(): String {
        pos++
        val sb = StringBuilder()
        while (text[pos] != '"') {
            if (text[pos] == '\\') pos++
            sb.append(text[pos++])
        }
        pos++
        return sb.toString()
    }

    private fun arr(): List<Any?> {
        pos++
        val out = ArrayList<Any?>()
        skip()
        if (text[pos] == ']') { pos++; return out }
        while (true) {
            out.add(value())
            skip()
            if (text[pos++] == ']') return out
        }
    }

    private fun obj(): Map<String, Any?> {
        pos++
        val out = LinkedHashMap<String, Any?>()
        skip()
        if (text[pos] == '}') { pos++; return out }
        while (true) {
            skip()
            val key = str()
            skip()
            pos++
            out[key] = value()
            skip()
            if (text[pos++] == '}') return out
        }
    }
}

private val renamed = mapOf(
    "new" to "newInput", "free" to "close", "clone" to "copy", "exp_m1" to "expM1", "ln_1p" to "ln1p",
)

private fun camel(snake: String): String {
    val sb = StringBuilder()
    var up = false
    for (c in snake) {
        if (c == '_') up = true else { sb.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return sb.toString()
}

private fun headerNames(): List<String> {
    val header = File(root, "capi/include/ricemath_uncertain.h").readText()
    val re = Regex("(?m)^[^/\\n]*\\brm_uncertain_(\\w+)\\(")
    return re.findAll(header).map { it.groupValues[1] }.distinct().toList()
}

private fun wrapperText(): String =
    File(root, "kotlin/src/main/kotlin/com/ricemath/uncertain/kotlin").walk()
        .filter { it.extension == "kt" }.joinToString("\n") { it.readText() }

private fun notInPackage(): Map<String, String> =
    File(root, "kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t') }

private fun coverage() {
    val names = headerNames()
    require(names.isNotEmpty()) { "the header scan found no function" }
    val wrapper = wrapperText()
    val reasons = notInPackage()
    val missing = names.filter { name ->
        val call = renamed[name] ?: camel(name)
        !Regex("\\.$call\\(").containsMatchIn(wrapper) && name !in reasons
    }
    require(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for $missing" }
    println("coverage ok: ${names.size} header functions, ${reasons.size} with a reason")
}

private fun number(o: Any?): Double {
    if (o is Double) return o
    return when (val s = o.toString().lowercase()) {
        "nan" -> Double.NaN
        "inf", "infinity" -> Double.POSITIVE_INFINITY
        "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
        else -> s.toDouble()
    }
}

private fun doubles(list: Any?): DoubleArray = (list as List<*>).map { number(it) }.toDoubleArray()

private val used = HashSet<String>()

private fun unary(op: String, a: Uncertain): Uncertain? = when (op) {
    "neg" -> a.neg(); "exp" -> a.exp(); "exp2" -> a.exp2(); "exp_m1" -> a.expM1()
    "ln" -> a.ln(); "ln_1p" -> a.ln1p(); "log10" -> a.log10(); "log2" -> a.log2()
    "sqrt" -> a.sqrt(); "cbrt" -> a.cbrt(); "sin" -> a.sin(); "cos" -> a.cos(); "tan" -> a.tan()
    "asin" -> a.asin(); "acos" -> a.acos(); "atan" -> a.atan(); "sinh" -> a.sinh()
    "cosh" -> a.cosh(); "tanh" -> a.tanh(); "asinh" -> a.asinh(); "acosh" -> a.acosh()
    "atanh" -> a.atanh(); "abs" -> a.abs(); "erf" -> a.erf(); "erfc" -> a.erfc(); "gamma" -> a.gamma()
    else -> null
}

private fun evaluate(node: Map<*, *>, inputs: Array<Uncertain>): Uncertain {
    node["input"]?.let { return inputs[number(it).toInt()].copy() }
    node["constant"]?.let { return Uncertain.exact(number(it)) }
    val args = node["args"] as List<*>
    val op = node["op"] as String
    used.add(op)
    val a = evaluate(args[0] as Map<*, *>, inputs)
    if (args.size == 1) return unary(op, a) ?: throw IllegalStateException("unknown operation $op")
    val second = args[1] as Map<*, *>
    val b = evaluate(second, inputs)
    return when (op) {
        "add" -> a.add(b); "sub" -> a.sub(b); "mul" -> a.mul(b); "div" -> a.div(b)
        "pow" -> a.pow(b); "atan2" -> a.atan2(b); "hypot" -> a.hypot(b)
        "log" -> a.log(base = b.nominal())
        "powf" -> a.powf(exponent = b.nominal())
        "powi" -> a.powi(exponent = number(second["constant"]).toInt())
        else -> throw IllegalStateException("unknown operation $op")
    }
}

private fun check(actual: Double, raw: Any?, tolerance: Double, label: String) {
    val expected = number(raw)
    if (expected.isNaN() || expected.isInfinite()) {
        require((expected.isNaN() && actual.isNaN()) || actual == expected) { "$label: $actual != $expected" }
        return
    }
    val scale = if (expected == 0.0) 1.0 else Math.abs(expected)
    val delta = Math.abs(actual - expected) / scale
    require(!delta.isNaN() && delta <= tolerance) { "$label: $actual != $expected, error $delta" }
}

private fun replay(cases: String, results: String): Int {
    val doc = Json(File(root, "tools/oracle/$cases").readText()).value() as Map<*, *>
    val list = doc["cases"] as List<*>
    val lines = File(root, "tests/fixtures/$results").readLines()
    val header = Json(lines[0]).value() as Map<*, *>
    val tolerance = number(header["tolerance_rel"])
    val byFunction = header["tolerance_rel_by_function"] as? Map<*, *> ?: emptyMap<Any, Any>()
    require(lines.size - 1 == list.size) { "case counts differ in $cases" }
    var compared = 0
    for (i in list.indices) {
        val c = list[i] as Map<*, *>
        val row = Json(lines[i + 1]).value() as Map<*, *>
        require(number(row["id"]) == number(c["id"])) { "row id differs at $i" }
        val outcome = row["o_outcome"]
        if (outcome != null && outcome != "values") continue
        val fn = c["function"]
        val tol = if (fn != null && byFunction.containsKey(fn)) number(byFunction[fn]) else tolerance
        val label = "$cases case ${c["id"]}"
        val nominals = doubles(c["nominals"])
        val cov = (c["covariance"] as List<*>).map { doubles(it) }.toTypedArray()
        val expression = c["expression"] as Map<*, *>
        evaluate(expression, Uncertain.correlatedValues(nominals, cov)).use { v ->
            check(v.nominal(), row["nominal"], tol, "$label nominal")
            check(v.stdDev(), row["std_dev"], tol, "$label std_dev")
        }
        val independent = Array(nominals.size) { Uncertain.newInput(nominals[it], 1.0) }
        evaluate(expression, independent).use { v ->
            val expected = doubles(row["derivatives"])
            for (j in independent.indices) {
                val actual = try { v.derivative(independent[j]) } catch (e: UncertainException) { 0.0 }
                check(actual, expected[j], tol, "$label derivative $j")
            }
        }
        compared++
    }
    return compared
}

private fun replayTest() {
    val arith = replay("cases_arith.json", "arith_o.jsonl")
    val math = replay("cases_math.json", "math_o.jsonl")
    require(arith > 0 && math > 0) { "too few cases replayed: $arith $math" }
    println("replay ok (double): $arith arithmetic cases, $math function cases")
    println("replay float: no replay data has a float form; the C library works in double")
    val none = headerNames().filter { n ->
        val k = camel(n)
        n !in used && k !in used && n !in setOf("new", "free", "clone", "add", "sub", "mul", "div", "neg")
    }
    println("no replay data for these functions (the fit, text and combine functions have own tests in Java): $none")
}

private fun errors() {
    val e = try { Uncertain.newInput(nominal = 1.0, stdDev = -1.0); null } catch (x: UncertainException) { x }
    require(e != null) { "a negative standard deviation must throw" }
    require(e.kind() == ErrorKind.INVALID_STD_DEV) { "kind ${e.kind()}" }
    require(e.function() == "rm_uncertain_new") { "function ${e.function()}" }
    require(e.statusName() == "invalid_std_dev") { "status ${e.statusName()}" }
    val s = try {
        Uncertain.correlatedValues(doubleArrayOf(1.0, 2.0), arrayOf(doubleArrayOf(1.0, 0.5), doubleArrayOf(0.4, 1.0)))
        null
    } catch (x: UncertainException) { x }
    require(s != null && s.kind() == ErrorKind.NOT_SYMMETRIC) { "not symmetric: $s" }
    val closed = Uncertain.exact(1.0)
    closed.close()
    closed.close()
    Uncertain.exact(1L shl 53).use { x ->
        require(x.nominal() == (1L shl 53).toDouble() && x.stdDev() == 0.0) { "exact 2^53" }
    }
    val badWhole = try { Uncertain.exact((1L shl 53) + 1L); null } catch (x: UncertainException) { x }
    require(badWhole != null && badWhole.kind() == ErrorKind.INEXACT_INTEGER && badWhole.statusName() == "inexact_integer") {
        "inexact 2^53 + 1: $badWhole"
    }
    val state = try { closed.nominal(); null } catch (x: IllegalStateException) { x }
    require(state != null) { "a closed value must not be used" }
    Uncertain.newInput(2.0, 0.5).use { v ->
        require(v.nominal() == 2.0 && v.stdDev() == 0.5) { "named arguments" }
    }
    val combined = Uncertain.weightedMean(doubleArrayOf(1.0, 1.2, 0.9), doubleArrayOf(0.1, 0.1, 0.1))
    require(combined.dof == 2L && Math.abs(combined.mean - 1.0333333333) < 1e-9) { "weighted mean $combined" }
    val fit = Uncertain.fitLineWeighted(
        x = doubleArrayOf(0.0, 1.0, 2.0, 3.0), y = doubleArrayOf(1.0, 3.0, 5.0, 7.0),
        sy = doubleArrayOf(0.1, 0.1, 0.1, 0.1),
    )
    require(fit.dof == 2L && Math.abs(fit.params[1] - 2.0) < 1e-9) { "fit $fit" }
    require(Uncertain.format(0.2, 0.01) == "0.200+/-0.010") { "format" }
    val ratio = Uncertain.ratioInterval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96)
    require(ratio.kind.name == "BOUNDED" && ratio.low != null) { "ratio $ratio" }
    require(TextOptions().digits == 2) { "default options" }
    println("errors ok")
}

private fun blocks(page: String, lang: String): List<String> =
    Regex("```$lang\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).findAll(page).map { it.groupValues[1] }.toList()

private fun page() {
    val page = File(root, "kotlin/README.md").readText()
    require(!page.contains("package: in preparation")) { "the page still says in preparation" }
    val shown = blocks(page, "text")
    val area = Uncertain.newInput(4.00, 0.02).mul(Uncertain.newInput(3.00, 0.01))
    val line = String.format(Locale.ROOT, "%.2f +/- %.3f", area.nominal(), area.stdDev())
    require(shown[0].trim() == line) { "page example output '${shown[0].trim()}' != '$line'" }
    val e = try { Uncertain.newInput(1.0, -0.5); null } catch (x: UncertainException) { x }
    require(e != null && shown[1].trim() == "${e.kind()} ${e.function()} ${e.statusName()}") { "page error text" }
    require(blocks(page, "kotlin").size >= 2) { "page code blocks" }
    println("page ok")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replayTest()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
