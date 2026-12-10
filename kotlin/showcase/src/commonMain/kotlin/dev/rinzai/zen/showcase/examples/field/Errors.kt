package dev.rinzai.zen.showcase.examples.field

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.Money
import dev.rinzai.zen.colorpicker.ColorPicker
import dev.rinzai.zen.combobox.Combobox
import dev.rinzai.zen.combobox.ComboboxList
import dev.rinzai.zen.combobox.ComboboxPopup
import dev.rinzai.zen.combobox.ComboboxSearch
import dev.rinzai.zen.combobox.ComboboxTrigger
import dev.rinzai.zen.datepicker.DatePicker
import dev.rinzai.zen.field.Field
import dev.rinzai.zen.input.Input
import dev.rinzai.zen.moneyinput.MoneyInput
import dev.rinzai.zen.monthpicker.MonthPicker
import dev.rinzai.zen.numberfield.NumberField
import dev.rinzai.zen.select.Select
import dev.rinzai.zen.select.SelectItem
import dev.rinzai.zen.taginput.TagInput
import dev.rinzai.zen.textarea.Textarea
import dev.rinzai.zen.timefield.TimeField

/** Every control a Field names shows its error alike: a red border, with a red halo while it has focus. */
@Composable
fun Errors() {
    var payee by remember { mutableStateOf("") }
    var amount by remember { mutableStateOf<Money?>(null) }
    var split by remember { mutableStateOf<Double?>(null) }
    var category by remember { mutableStateOf<String?>(null) }
    var account by remember { mutableStateOf<String?>(null) }
    var due by remember { mutableStateOf<String?>(null) }
    var month by remember { mutableStateOf<String?>(null) }
    var time by remember { mutableStateOf<String?>(null) }
    var colour by remember { mutableStateOf<String?>(null) }
    var labels by remember { mutableStateOf(emptyList<String>()) }
    var note by remember { mutableStateOf("") }
    Column(Modifier.widthIn(max = 672.dp).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(16.dp)) {
                Field("Payee", error = "Say who was paid.") { Input(payee, { payee = it }, placeholder = "Who was paid") }
                Field("Split between", error = "One person at least.") { NumberField(split, { v, _ -> split = v }, min = 1.0) }
                Field("Account", error = "Pick an account.") {
                    Combobox(listOf("Checking", "Savings"), account, { account = it }) {
                        ComboboxTrigger(Modifier.fillMaxWidth(), placeholder = "Pick an account")
                        ComboboxPopup {
                            ComboboxSearch()
                            ComboboxList<String>()
                        }
                    }
                }
                Field("Month", error = "Pick a month.") { MonthPicker(month, { month = it }) }
                Field("Colour", error = "Pick a colour.") { ColorPicker(colour, { colour = it }) }
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(16.dp)) {
                Field("Amount", error = "Enter an amount.") { MoneyInput(amount, { amount = it }, "USD", locale = "en-US") }
                Field("Category", error = "Pick a category.") {
                    Select(category, { category = it }, placeholder = "Pick one") {
                        SelectItem("rent", "Rent")
                        SelectItem("groceries", "Groceries")
                    }
                }
                Field("Due", error = "Pick a day.") { DatePicker(due, { due = it }) }
                Field("Reminder at", error = "Pick a time.") { TimeField(time, { time = it }) }
                Field("Labels", error = "Add a label.") { TagInput(labels, { labels = it }, placeholder = "Add a label") }
            }
        }
        Field("Note", error = "Say what it's for.") { Textarea(note, { note = it }, placeholder = "What it's for") }
    }
}
