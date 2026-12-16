package dev.rinzai.zen

import androidx.compose.runtime.Composable

// The browser's HTTP cache keeps what it fetches.
@Composable
internal actual fun rememberImageFetcher(): suspend (String) -> ByteArray = ::fetchBytes
