package dev.rinzai.zen

import kotlin.test.Test
import kotlin.test.assertEquals

class NumeralsTest {
    @Test
    fun readsDigitsFromAnyScriptAsAscii() {
        for (digits in listOf("٠١٢٣٤٥٦٧٨٩", "۰۱۲۳۴۵۶۷۸۹", "०१२३४५६७८९", "০১২৩৪৫৬৭৮৯", "０１２３４５６７８９", "0123456789")) {
            assertEquals("0123456789", toAsciiDigits(digits), digits)
        }
        assertEquals("1٬234٫5 ₹ a-b", toAsciiDigits("١٬٢٣٤٫٥ ₹ a-b"))
    }

    @Test
    fun givesTheLocalesDecimalAndGroupingSeparators() {
        assertEquals(NumberSymbols(".", ","), numberSymbols("en-US"))
        assertEquals(NumberSymbols(",", "."), numberSymbols("de-DE"))
        assertEquals(NumberSymbols(",", " "), numberSymbols("fr-FR"))
    }
}
