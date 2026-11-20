package dev.rinzai.zen

/** Runs of consecutive items: a null (no value) breaks them, as a gap in a line. */
internal fun <T : Any> runs(items: List<T?>): List<List<T>> {
    val out = mutableListOf<List<T>>()
    var run = mutableListOf<T>()
    for (item in items) {
        if (item != null) run += item
        else if (run.isNotEmpty()) {
            out += run
            run = mutableListOf()
        }
    }
    if (run.isNotEmpty()) out += run
    return out
}
