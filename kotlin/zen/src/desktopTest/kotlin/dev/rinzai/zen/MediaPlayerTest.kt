package dev.rinzai.zen

import dev.rinzai.zen.media.AudioEngine
import dev.rinzai.zen.media.MediaPlayer
import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class MediaPlayerTest {
    /** An engine whose platform won't play until `allowed`, as a browser before any tap. */
    private class Engine : AudioEngine {
        var allowed = false
        override suspend fun load(bytes: ByteArray) {}
        override fun play(blocked: () -> Unit) {
            if (!allowed) blocked()
        }
        override fun pause() {}
        override fun seek(seconds: Double) {}
        override fun setVolume(volume: Double) {}
        override val position = 0.0
        override val duration = 10.0
        override val finished = false
        override fun release() {}
    }

    @Test
    fun saysWhenThePlatformWontPlayWithoutATapFirstUntilItPlays() {
        val engine = Engine()
        val player = MediaPlayer().also { it.engine = engine }
        player.play()
        assertTrue(player.blocked)
        assertFalse(player.playing)
        engine.allowed = true
        player.toggle()
        assertFalse(player.blocked)
        assertTrue(player.playing)
    }
}
