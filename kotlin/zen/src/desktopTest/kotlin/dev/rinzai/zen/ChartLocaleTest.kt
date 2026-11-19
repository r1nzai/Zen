package dev.rinzai.zen

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.chart.Chart
import dev.rinzai.zen.chart.DonutChart
import dev.rinzai.zen.chart.DonutItem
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

    @Test
    fun donutWritesSharesInTheLocaleProvidersLocale() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                CompositionLocalProvider(LocalLocale provides "ar-EG") {
                    DonutChart(listOf(DonutItem("a", "Home", 60.0), DonutItem("b", "Food", 40.0)), "Spending", formatValue = { "60" })
                }
            }
        }
        val share = formatNumber(0.6, "ar-EG", NumberOptions(NumberStyle.Percent, maximumFractionDigits = 0))
        onNodeWithContentDescription("Home: 60 ($share)", useUnmergedTree = true).assertExists()
    }
}
