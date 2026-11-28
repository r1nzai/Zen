package dev.rinzai.zen.showcase.examples.combobox

import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.Text
import dev.rinzai.zen.combobox.Combobox
import dev.rinzai.zen.combobox.ComboboxEmpty
import dev.rinzai.zen.combobox.ComboboxList
import dev.rinzai.zen.combobox.ComboboxPopup
import dev.rinzai.zen.combobox.ComboboxSearch
import dev.rinzai.zen.combobox.ComboboxTrigger
import kotlinx.coroutines.delay

private val PAYEES = listOf(
    "Acme Energy", "Bluebird Books", "City Water", "Corner Bakery", "Daily Grocer", "Fern & Co", "Harbour Gym",
    "Metro Transit", "Northside Pharmacy", "Oak Street Rent", "Paperleaf Cafe", "Riverside Clinic", "Summit Internet", "Westgate Cinema",
)

/** Stands in for a request to your server, which does the searching. */
private suspend fun searchPayees(query: String): List<String> {
    delay(400)
    return PAYEES.filter { it.contains(query, ignoreCase = true) }
}

/** Items searched on a server as you type (onQueryChange), shown as they come (filter), with "Searching…" meanwhile. */
@Composable
fun ServerSearch() {
    var payee by remember { mutableStateOf<String?>(null) }
    var query by remember { mutableStateOf("") }
    var found by remember { mutableStateOf(emptyList<String>()) }
    var searching by remember { mutableStateOf(false) }
    // A new query cancels the search before it.
    LaunchedEffect(query) {
        if (query.isEmpty()) {
            found = emptyList()
            searching = false
        } else {
            searching = true
            found = searchPayees(query)
            searching = false
        }
    }
    Combobox(
        found,
        payee,
        { payee = it },
        filter = { _, _ -> true },
        selectedItems = listOfNotNull(payee),
        onQueryChange = { query = it },
    ) {
        ComboboxTrigger(Modifier.width(288.dp), placeholder = "Find a payee", label = "Payee")
        ComboboxPopup {
            ComboboxSearch(placeholder = "Type a name")
            ComboboxList<String> {
                ComboboxEmpty { Text(if (searching) "Searching…" else if (query.isNotEmpty()) "No payee by that name" else "Type to search") }
            }
        }
    }
}
