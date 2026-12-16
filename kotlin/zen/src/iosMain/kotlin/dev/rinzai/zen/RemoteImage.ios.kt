package dev.rinzai.zen

import androidx.compose.runtime.Composable
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.withContext
import platform.Foundation.NSData
import platform.Foundation.NSURL
import platform.Foundation.dataWithContentsOfURL

internal actual suspend fun fetchBytes(url: String): ByteArray = withContext(Dispatchers.IO) {
    (NSURL.URLWithString(url)?.let { NSData.dataWithContentsOfURL(it) } ?: error("Can't load $url")).toByteArray()
}

@Composable
internal actual fun rememberImageFetcher(): suspend (String) -> ByteArray = ::fetchBytes
