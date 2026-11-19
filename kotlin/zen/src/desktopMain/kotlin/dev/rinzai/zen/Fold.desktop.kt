package dev.rinzai.zen

import java.text.Normalizer
import java.util.Locale

internal actual fun localeLowercase(text: String, locale: String): String = text.lowercase(Locale.forLanguageTag(locale))

internal actual fun decompose(text: String): String = Normalizer.normalize(text, Normalizer.Form.NFD)
