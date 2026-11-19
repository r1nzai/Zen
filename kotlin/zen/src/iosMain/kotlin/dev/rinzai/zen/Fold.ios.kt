package dev.rinzai.zen

import platform.Foundation.NSLocale
import platform.Foundation.NSString
import platform.Foundation.decomposedStringWithCanonicalMapping
import platform.Foundation.lowercaseStringWithLocale

@Suppress("CAST_NEVER_SUCCEEDS")
internal actual fun localeLowercase(text: String, locale: String): String =
    (text as NSString).lowercaseStringWithLocale(NSLocale(localeIdentifier = locale.replace('-', '_')))

@Suppress("CAST_NEVER_SUCCEEDS")
internal actual fun decompose(text: String): String = (text as NSString).decomposedStringWithCanonicalMapping
