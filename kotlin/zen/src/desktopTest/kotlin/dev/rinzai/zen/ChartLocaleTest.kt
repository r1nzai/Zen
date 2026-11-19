package dev.rinzai.zen

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.chart.Chart
import kotlin.test.Test

@OptIn(ExperimentalTestApi::class)
class ChartLocaleTest {
    @Test
    fun writesItsNumbersInTheLocaleProvidersLocaleByDefault() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                CompositionLocalProvider(LocalLocale provides "de-DE") {
                    Chart(listOf("Jan" to 1_500_000.0), { it.first }, "Spend") { line("Spend") { it.second } }
                }
            }
        }
        val compact = formatNumber(1_500_000.0, "de-DE", NumberOptions(maximumFractionDigits = 1, notation = Notation.Compact))
        onNodeWithText("Jan: Spend $compact", useUnmergedTree = true).assertExists()
    }
}
