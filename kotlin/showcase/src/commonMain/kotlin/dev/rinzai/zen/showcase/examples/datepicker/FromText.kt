package dev.rinzai.zen.showcase.examples.datepicker

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.datepicker.DatePicker
import dev.rinzai.zen.field.Field
import dev.rinzai.zen.parseDate

private data class Imported(val payee: String, val date: String)

// Rows from a bank's CSV: dates come as text, not all of them dates.
private val IMPORTED = listOf(
    Imported("City Water", "2026-9-3"),
    Imported("Corner Bakery", "2026-02-31"),
    Imported("Harbour Gym", "03/09/2026"),
)

/** Dates from elsewhere (an import, a URL) go through parseDate: a real one is a DateString, anything else null, to be picked. */
@Composable
fun FromText() {
    val dates = remember { mutableStateListOf(*IMPORTED.map { parseDate(it.date) }.toTypedArray()) }
    Column(Modifier.width(256.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        IMPORTED.forEachIndexed { i, row ->
            Field(row.payee, error = if (dates[i] == null) "\"${row.date}\" isn't a date: pick one." else null) {
                DatePicker(dates[i], { dates[i] = it }, locale = "en-US")
            }
        }
    }
}
