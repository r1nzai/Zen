package dev.rinzai.zen

import androidx.compose.ui.graphics.ImageBitmap
import dev.rinzai.zen.media.MediaActions
import dev.rinzai.zen.media.NowPlaying
import dev.rinzai.zen.media.PlatformMediaSession
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertSame
import kotlin.test.assertTrue

class NowPlayingTest {
    /** The app's one session, as a page has one navigator.mediaSession. */
    private class Platform : PlatformMediaSession {
        var title: String? = null
        var playing = false
        var position = 0.0
        var actions: MediaActions? = null
        var released = false

        override fun metadata(title: String?, artist: String?, album: String?, artwork: ImageBitmap?, duration: Double) {
            this.title = title
        }

        override fun state(playing: Boolean, position: Double, rate: Double) {
            this.playing = playing
            this.position = position
        }

        override fun actions(actions: MediaActions) {
            this.actions = actions
        }

        override fun release() {
            released = true
        }
    }

    private fun actions() = MediaActions({}, {}, {}, {}, null, null)

    @Test
    fun theSessionOpenedLastShowsAndTheOneBeforeShowsAgainWhenItCloses() {
        val platform = Platform()
        var made = 0
        val nowPlaying = NowPlaying()
        val create = { made++; platform }
        val a = nowPlaying.Owner(create).apply { open() }
        val aActions = actions()
        a.metadata("A", null, null, null, 187.0)
        a.state(false, 10.0, 1.0)
        a.actions(aActions)
        val b = nowPlaying.Owner(create).apply { open() }
        val bActions = actions()
        b.metadata("B", null, null, null, 187.0)
        b.state(true, 42.0, 1.0)
        b.actions(bActions)
        a.metadata("A, renamed", null, null, null, 187.0)
        assertEquals("B", platform.title)
        assertSame(bActions, platform.actions)

        b.release()
        assertEquals("A, renamed", platform.title)
        assertFalse(platform.playing)
        assertEquals(10.0, platform.position)
        assertSame(aActions, platform.actions)
        assertFalse(platform.released)

        a.release()
        assertTrue(platform.released)
        assertEquals(1, made)
    }

    @Test
    fun aSessionClosingUnderTheOneShowingLeavesItBe() {
        val platform = Platform()
        val nowPlaying = NowPlaying()
        val a = nowPlaying.Owner { platform }.apply { open() }
        a.metadata("A", null, null, null, 0.0)
        val b = nowPlaying.Owner { platform }.apply { open() }
        val bActions = actions()
        b.metadata("B", null, null, null, 0.0)
        b.actions(bActions)
        a.release()
        assertEquals("B", platform.title)
        assertSame(bActions, platform.actions)
        assertFalse(platform.released)
    }
}
