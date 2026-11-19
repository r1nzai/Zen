package dev.rinzai.zen

import kotlin.test.Test
import kotlin.test.assertEquals

class FxTest {
    @Test
    fun roundsHalvesAwayFromZeroSoARefundMirrorsItsCharge() {
        assertEquals(3L, convertMinor(250, 0.01, "USD", "USD"))
        assertEquals(-3L, convertMinor(-250, 0.01, "USD", "USD"))
        assertEquals(0L, convertMinor(-30, 0.01, "USD", "USD"))
    }
}
