package dev.rinzai.zen.media

import androidx.compose.runtime.Composable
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

/** The OS's now-playing session, for as long as it's composed. */
internal interface PlatformMediaSession {
    fun metadata(title: String?, artist: String?, album: String?, artwork: ImageBitmap?, duration: Double)
    fun state(playing: Boolean, position: Double, rate: Double)
    fun actions(actions: MediaActions)
}

/** The platform's session, released when it leaves the composition; null where there's none. */
@Composable
internal expect fun rememberPlatformMediaSession(): PlatformMediaSession?
