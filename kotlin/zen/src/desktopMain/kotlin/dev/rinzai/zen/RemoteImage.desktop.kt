package dev.rinzai.zen

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.net.URI

internal actual suspend fun fetchBytes(url: String): ByteArray =
    withContext(Dispatchers.IO) { URI(url).toURL().openStream().use { it.readBytes() } }
