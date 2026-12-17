package dev.rinzai.zen

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.runBlocking
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class VirtualListTest {
    @Test
    fun allowsForWhatScrollsAboveTheList() = runComposeUiTest {
        lateinit var scroll: ScrollState
        var shown = emptyList<Int>()
        setContent {
            scroll = rememberScrollState()
            val rows = rememberVirtualList(1000, 20.dp, scroll, offset = 400.dp, overscan = 2)
            shown = rows.items.map { it.index }
            Column(Modifier.height(100.dp).verticalScroll(scroll)) {
                Box(Modifier.height(400.dp))
                Box(Modifier.height(rows.paddingTop))
                for (item in rows.items) key(item.index) { Box(Modifier.height(20.dp)) }
                Box(Modifier.height(rows.paddingBottom))
            }
        }
        // The 400dp header, then 1000dp further: row 50 at the top.
        val px = (1400 * density.density).toInt()
        runOnIdle { runBlocking { scroll.scrollTo(px) } }
        waitForIdle()
        assertEquals((48 until 57).toList(), shown)
    }
}
