package dev.rinzai.zen

// The browser's HTTP cache keeps what it fetches.
internal actual suspend fun fetchImageBytes(url: String): ByteArray = fetchBytes(url)
