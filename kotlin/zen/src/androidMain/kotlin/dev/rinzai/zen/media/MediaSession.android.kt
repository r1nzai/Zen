package dev.rinzai.zen.media

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.os.Handler
import android.os.Looper
import kotlin.time.Duration
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.drawable.Icon
import android.media.MediaMetadata
import android.media.session.MediaSession as AndroidSession
import android.media.session.PlaybackState
import android.os.Build
import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalContext

@Composable
internal actual fun rememberPlatformMediaSession(): PlatformMediaSession? {
    val context = LocalContext.current.applicationContext
    return rememberNowPlaying { AndroidMediaSession(context) }
}

private const val CHANNEL = "dev.rinzai.zen.media"
private const val NOTIFICATION = 0x5a454e
private const val ACTION = "dev.rinzai.zen.media.ACTION"

/** Runs a notification button's action; false if `intent` isn't one. */
private fun dispatch(intent: Intent?, a: MediaActions): Boolean {
    if (intent?.action != ACTION && intent?.hasExtra(ACTION) != true) return false
    when (intent.getStringExtra(ACTION)) {
        "play" -> a.play()
        "pause" -> a.pause()
        "previous" -> a.previous?.invoke()
        "next" -> a.next?.invoke()
        else -> return false
    }
    return true
}

/**
 * A media session and its notification, as Chrome keeps for a page that plays: the lock screen,
 * the shade's controls and headset buttons go to it. From Android 13 the system draws the
 * controls from the session; before, the notification's buttons are ours.
 */
private class AndroidMediaSession(
    private val context: Context,
    private val icons: MediaNotificationIcons = MediaNotificationIcons(),
    /** How long it stays in the foreground once paused; null: until it's released. */
    private val pausedTimeout: Duration? = Duration.ZERO,
    /** The app's own service it's in the foreground of, and its buttons go to; Zen's otherwise. */
    private val service: Service? = null,
) : PlatformMediaSession {
    private val host: ForegroundHost = service?.let(::AppServiceHost) ?: PlaybackService.Host(context)
    private val handler = Handler(Looper.getMainLooper())
    private val letGo = Runnable { host.detach() }
    private var pauseTimed = false
    private val session = AndroidSession(context, "Zen")
    private val notifications = context.getSystemService(NotificationManager::class.java)
    private var actions: MediaActions? = null
    private var playing = false
    private var described = false
    private var started = false

    // Without a service of the app's, the buttons are broadcasts to the running app.
    private val receiver = if (service != null) null else object : BroadcastReceiver() {
        override fun onReceive(c: Context, intent: Intent) {
            actions?.let { dispatch(intent, it) }
        }
    }

    init {
        notifications.createNotificationChannel(
            NotificationChannel(CHANNEL, "Now playing", NotificationManager.IMPORTANCE_LOW).apply { setShowBadge(false) },
        )
        session.setCallback(object : AndroidSession.Callback() {
            override fun onPlay() { actions?.play() }
            override fun onPause() { actions?.pause() }
            override fun onSeekTo(pos: Long) { actions?.seekTo(pos / 1000.0) }
            override fun onFastForward() { actions?.seekBy(true) }
            override fun onRewind() { actions?.seekBy(false) }
            override fun onSkipToPrevious() { actions?.previous?.invoke() }
            override fun onSkipToNext() { actions?.next?.invoke() }
        })
        if (receiver != null) {
            val filter = IntentFilter(ACTION)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) context.registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED)
            else context.registerReceiver(receiver, filter)
        }
    }

    override fun metadata(title: String?, artist: String?, album: String?, artwork: ImageBitmap?, duration: Double) {
        described = title != null || artist != null || album != null || artwork != null
        session.setMetadata(
            MediaMetadata.Builder().apply {
                title?.let { putString(MediaMetadata.METADATA_KEY_TITLE, it) }
                artist?.let { putString(MediaMetadata.METADATA_KEY_ARTIST, it) }
                album?.let { putString(MediaMetadata.METADATA_KEY_ALBUM, it) }
                artwork?.let { putBitmap(MediaMetadata.METADATA_KEY_ART, it.asAndroidBitmap()) }
                if (duration > 0) putLong(MediaMetadata.METADATA_KEY_DURATION, (duration * 1000).toLong())
            }.build(),
        )
        post()
    }

    override fun state(playing: Boolean, position: Double, rate: Double) {
        this.playing = playing
        if (playing) started = true
        session.setPlaybackState(
            PlaybackState.Builder()
                .setState(
                    if (playing) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED,
                    (position * 1000).toLong(),
                    if (playing) rate.toFloat() else 0f,
                    SystemClock.elapsedRealtime(),
                )
                .setActions(available())
                .build(),
        )
        post()
    }

    override fun actions(actions: MediaActions) {
        this.actions = actions
        post()
    }

    private fun available(): Long {
        var a = PlaybackState.ACTION_PLAY or PlaybackState.ACTION_PAUSE or PlaybackState.ACTION_PLAY_PAUSE or
            PlaybackState.ACTION_SEEK_TO or PlaybackState.ACTION_FAST_FORWARD or PlaybackState.ACTION_REWIND
        if (actions?.previous != null) a = a or PlaybackState.ACTION_SKIP_TO_PREVIOUS
        if (actions?.next != null) a = a or PlaybackState.ACTION_SKIP_TO_NEXT
        return a
    }

    // Shown once something has played, as Chrome shows a page's; it stays while paused, and can be swiped away then.
    private fun post() {
        if (!described || !started) return
        session.isActive = true
        val buttons = buildList {
            if (actions?.previous != null) add(button("previous", icons.previous, "Previous"))
            add(if (playing) button("pause", icons.pause, "Pause") else button("play", icons.play, "Play"))
            if (actions?.next != null) add(button("next", icons.next, "Next"))
        }
        val main = buttons.indices.toList().toIntArray()
        val open = context.packageManager.getLaunchIntentForPackage(context.packageName)
            ?.let { PendingIntent.getActivity(context, 0, it, PendingIntent.FLAG_IMMUTABLE) }
        val notification = Notification.Builder(context, CHANNEL)
            .setSmallIcon(icons.small.takeIf { it != 0 } ?: context.applicationInfo.icon.takeIf { it != 0 } ?: android.R.drawable.ic_media_play)
            .setStyle(Notification.MediaStyle().setMediaSession(session.sessionToken).setShowActionsInCompactView(*main))
            .setVisibility(Notification.VISIBILITY_PUBLIC)
            .setOngoing(playing)
            .setContentIntent(open)
            .apply { buttons.forEach(::addAction) }
            .build()
        notifications.notify(NOTIFICATION, notification)
        if (playing) {
            handler.removeCallbacks(letGo)
            pauseTimed = false
        }
        host.show(NOTIFICATION, notification, playing)
        // Timed from the pause, not from each update while paused.
        if (!playing && !pauseTimed) {
            pauseTimed = true
            when (pausedTimeout) {
                null -> {}
                Duration.ZERO -> host.detach()
                else -> handler.postDelayed(letGo, pausedTimeout.inWholeMilliseconds)
            }
        }
    }

    private fun button(action: String, icon: Int, label: String): Notification.Action {
        val flags = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        // To the app's service, they start it again if the process has gone: it makes its player
        // and session anew, and hands the intent to BackgroundMediaSession.handle.
        val pending = if (service != null) {
            PendingIntent.getService(context, action.hashCode(), Intent(context, service::class.java).setAction(ACTION).putExtra(ACTION, action), flags)
        } else {
            PendingIntent.getBroadcast(context, action.hashCode(), Intent(ACTION).setPackage(context.packageName).putExtra(ACTION, action), flags)
        }
        return Notification.Action.Builder(Icon.createWithResource(context, icon), label, pending).build()
    }

    override fun release() {
        handler.removeCallbacks(letGo)
        host.close()
        notifications.cancel(NOTIFICATION)
        receiver?.let(context::unregisterReceiver)
        session.release()
    }
}

/**
 * A MediaSession that something outside composition owns: a Service holding the player, so the
 * music outlives the activity (swiped away from recents, or destroyed in the background). It
 * follows `player` as the composable does, and runs the same playback service while it plays.
 * Set what's playing with `metadata`; `close` it when the player goes. `icons` are the
 * notification's (drawable resources).
 *
 * Paused, it stays in the foreground (without keeping the CPU and Wi-Fi up) for `pausedTimeout`,
 * then lets go, its notification staying to be swiped away; null keeps it there until closed.
 * Long enough, and a player in a service of the app's own is still there to play from the lock
 * screen after a while paused, where the system would otherwise stop it.
 *
 * With `service` (the app's own, holding the player; declare it with
 * `android:foregroundServiceType="mediaPlayback"`), that service is the one in the foreground, and
 * the notification's buttons go to it: after the process has gone, a press starts it again. Hand
 * each intent its onStartCommand gets to `handle`. Start that service with startService, not
 * startForegroundService: it goes to the foreground once something plays, which may be later than
 * the system's few seconds for one started in the foreground.
 */
class BackgroundMediaSession(
    context: Context,
    private val player: MediaSessionPlayer,
    private val onPrevious: (() -> Unit)? = null,
    private val onNext: (() -> Unit)? = null,
    seekOffset: Double = 10.0,
    icons: MediaNotificationIcons = MediaNotificationIcons(),
    pausedTimeout: Duration? = Duration.ZERO,
    service: Service? = null,
) : AutoCloseable {
    private val session = openNowPlaying { AndroidMediaSession(context.applicationContext, icons, pausedTimeout, service) }
    private val scope = MainScope()
    // With no Compose UI in the process, nothing else sends the player's state changes on.
    private val applying = Snapshot.registerGlobalWriteObserver { scope.launch { Snapshot.sendApplyNotifications() } }
    private var described: () -> Unit = {}

    private val actions = MediaActions(
        play = player::play,
        pause = player::pause,
        seekTo = player::seek,
        seekBy = { forward -> player.seek(player.currentTime + if (forward) seekOffset else -seekOffset) },
        previous = onPrevious,
        next = onNext,
    )

    init {
        session.actions(actions)
        scope.launch { session.follow(player) }
        // The length comes once the player knows it.
        scope.launch { snapshotFlow { player.duration }.collect { described() } }
    }

    /** What's playing, for the lock screen, the shade and the OS's controls. */
    fun metadata(title: String? = null, artist: String? = null, album: String? = null, artwork: ImageBitmap? = null) {
        described = { session.metadata(title, artist, album, artwork, player.duration) }
        described()
    }

    /** Runs a notification button's press, from the app service's onStartCommand; false if `intent` isn't one. */
    fun handle(intent: Intent?): Boolean = dispatch(intent, actions)

    override fun close() {
        applying.dispose()
        scope.cancel()
        session.release()
    }
}

/**
 * The media notification's icons, as drawable resources: `small` in the status bar (0: the app's
 * icon), and its buttons'. From Android 13 the system draws the buttons itself, with its own.
 */
data class MediaNotificationIcons(
    val small: Int = 0,
    val play: Int = android.R.drawable.ic_media_play,
    val pause: Int = android.R.drawable.ic_media_pause,
    val previous: Int = android.R.drawable.ic_media_previous,
    val next: Int = android.R.drawable.ic_media_next,
)
