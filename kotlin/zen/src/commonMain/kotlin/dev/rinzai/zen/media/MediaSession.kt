package dev.rinzai.zen.media

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.flow.collectLatest
import kotlin.math.abs
import kotlin.time.TimeSource
import androidx.compose.ui.graphics.ImageBitmap

/** What MediaSession needs from a player: a MediaPlayer, or your own (a video's, a web view's). Its state is read as Compose state. */
interface MediaSessionPlayer {
    val playing: Boolean
    /** Seconds in. */
    val currentTime: Double
    /** Seconds long; 0 until known. */
    val duration: Double
    val playbackRate: Double
    fun play()
    fun pause()
    fun seek(time: Double)
}

/**
 * Puts what's playing on the lock screen, the notification shade and the OS media controls (title,
 * artist, cover, position), and makes play, pause, seek, previous, next and the media keys control
 * `player`. `onPrevious` and `onNext` show those buttons; the skip buttons move `seekOffset`
 * seconds. While it plays, the app goes on playing in the background and with the screen off (on
 * Android, as a media playback service). Does nothing where the platform gives an app no way in
 * (the desktop, for now).
 */
@Composable
fun MediaSession(
    player: MediaSessionPlayer,
    title: String? = null,
    artist: String? = null,
    album: String? = null,
    artwork: ImageBitmap? = null,
    onPrevious: (() -> Unit)? = null,
    onNext: (() -> Unit)? = null,
    seekOffset: Double = 10.0,
) {
    val session = rememberPlatformMediaSession() ?: return
    val previous by rememberUpdatedState(onPrevious)
    val next by rememberUpdatedState(onNext)
    val offset by rememberUpdatedState(seekOffset)
    LaunchedEffect(session, title, artist, album, artwork, player.duration) {
        session.metadata(title, artist, album, artwork, player.duration)
    }
    LaunchedEffect(session, player) { session.follow(player) }
    val hasPrevious = onPrevious != null
    val hasNext = onNext != null
    val actions = remember(player, hasPrevious, hasNext) {
        MediaActions(
            play = player::play,
            pause = player::pause,
            seekTo = player::seek,
            seekBy = { forward -> player.seek(player.currentTime + if (forward) offset else -offset) },
            previous = if (hasPrevious) ({ previous?.invoke() }) else null,
            next = if (hasNext) ({ next?.invoke() }) else null,
        )
    }
    LaunchedEffect(session, actions) { session.actions(actions) }
}

/**
 * Keeps the session's state in step with `player` until cancelled: playing or not, and where it
 * is only when that jumps (more than a second off where the OS would have it), as the OS carries
 * the time on from there at the rate.
 */
internal suspend fun PlatformMediaSession.follow(player: MediaSessionPlayer) {
    snapshotFlow { Triple(player.playing, player.duration, player.playbackRate) }.collectLatest { (playing, _, rate) ->
        var at = player.currentTime
        var since = TimeSource.Monotonic.markNow()
        state(playing, at, rate)
        snapshotFlow { player.currentTime }.collect { now ->
            val expected = at + if (playing) since.elapsedNow().inWholeMilliseconds / 1000.0 * rate else 0.0
            if (abs(now - expected) > 1.0) {
                at = now
                since = TimeSource.Monotonic.markNow()
                state(playing, now, rate)
            }
        }
    }
}

/** What the OS's controls do to the player. */
internal class MediaActions(
    val play: () -> Unit,
    val pause: () -> Unit,
    val seekTo: (Double) -> Unit,
    val seekBy: (forward: Boolean) -> Unit,
    val previous: (() -> Unit)?,
    val next: (() -> Unit)?,
)

/** The OS's now-playing session. */
internal interface PlatformMediaSession {
    fun metadata(title: String?, artist: String?, album: String?, artwork: ImageBitmap?, duration: Double)
    fun state(playing: Boolean, position: Double, rate: Double)
    fun actions(actions: MediaActions)
    /** Shows nothing more, and lets go of what it holds. */
    fun release()
}

/**
 * The app's one now-playing session (a page's, on the web), shared by every MediaSession: the one
 * opened last shows on it, and when it closes the one before shows again. The platform's session
 * is made for the first and released after the last.
 */
internal class NowPlaying {
    private val owners = mutableListOf<Owner>()
    private var platform: PlatformMediaSession? = null

    /** One MediaSession's hold on it: keeps what it's told, and shows it while it's on top. */
    inner class Owner(private val create: () -> PlatformMediaSession) : PlatformMediaSession {
        private var metadata: (PlatformMediaSession.() -> Unit)? = null
        private var state: (PlatformMediaSession.() -> Unit)? = null
        private var actions: MediaActions? = null

        private val shown get() = if (owners.lastOrNull() === this) platform else null

        fun open() {
            owners += this
            show()
        }

        private fun show() {
            val p = platform ?: create().also { platform = it }
            metadata?.invoke(p)
            state?.invoke(p)
            actions?.let(p::actions)
        }

        override fun metadata(title: String?, artist: String?, album: String?, artwork: ImageBitmap?, duration: Double) {
            metadata = { metadata(title, artist, album, artwork, duration) }
            shown?.metadata(title, artist, album, artwork, duration)
        }

        override fun state(playing: Boolean, position: Double, rate: Double) {
            // Shown again later, it's where the OS would have carried it on to, as follow keeps it.
            val since = TimeSource.Monotonic.markNow()
            state = { state(playing, position + if (playing) since.elapsedNow().inWholeMilliseconds / 1000.0 * rate else 0.0, rate) }
            shown?.state(playing, position, rate)
        }

        override fun actions(actions: MediaActions) {
            this.actions = actions
            shown?.actions(actions)
        }

        override fun release() {
            val was = shown != null
            owners -= this
            if (!was) return
            val next = owners.lastOrNull()
            if (next != null) next.show()
            else {
                platform?.release()
                platform = null
            }
        }
    }
}

private val nowPlaying = NowPlaying()

/** A hold on the app's now-playing session for as long as it's composed; `create` makes the platform's. */
@Composable
internal fun rememberNowPlaying(create: () -> PlatformMediaSession): PlatformMediaSession {
    val owner = remember { nowPlaying.Owner(create) }
    DisposableEffect(owner) {
        owner.open()
        onDispose { owner.release() }
    }
    return owner
}

/** A hold on the app's now-playing session from outside composition; release it when done. */
internal fun openNowPlaying(create: () -> PlatformMediaSession): PlatformMediaSession =
    nowPlaying.Owner(create).apply { open() }

/** The platform's session, released when it leaves the composition; null where there's none. */
@Composable
internal expect fun rememberPlatformMediaSession(): PlatformMediaSession?
