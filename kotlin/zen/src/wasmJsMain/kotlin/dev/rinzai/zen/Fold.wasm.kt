package dev.rinzai.zen

internal actual fun localeLowercase(text: String, locale: String): String = js("text.toLocaleLowerCase(locale)")

internal actual fun decompose(text: String): String = js("text.normalize('NFD')")
