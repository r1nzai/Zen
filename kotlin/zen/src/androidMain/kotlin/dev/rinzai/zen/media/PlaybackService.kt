package dev.rinzai.zen.media

import android.app.Notification
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log

/**
 * Keeps the app running while a MediaSession plays, as a foreground media playback service: with
 * the screen off or the app in the background, the system doesn't stop or freeze it. It shows the
 * session's notification; let go (paused, or after a while paused), it stops, and the
 * notification stays, to be swiped away.
 */
class PlaybackService : Service() {
    private val locks by lazy { PlaybackLocks(this) }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        // Started, it must go to the foreground, even if it has been let go since.
        val shown = notification ?: return START_NOT_STICKY.also { stopSelf() }
        if (!startForegroundOf(this, id, shown)) return START_NOT_STICKY.also { stopSelf() }
        running = this
        if (!wanted) detach() else locks.hold(playing)
        return START_NOT_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) = detach()

    // Detached first, the notification stays, to be swiped away or played from again.
    private fun detach() {
        locks.hold(false)
        stopForeground(STOP_FOREGROUND_DETACH)
        stopSelf()
    }

    override fun onDestroy() {
        locks.hold(false)
        if (running === this) running = null
        super.onDestroy()
    }

    /** The foreground of Zen's own service, for a session that no service of the app's hosts. */
    internal class Host(private val context: Context) : ForegroundHost {
        override fun show(id: Int, notification: Notification, playing: Boolean) {
            PlaybackService.id = id
            PlaybackService.notification = notification
            PlaybackService.playing = playing
            val service = running
            if (service != null) {
                service.locks.hold(playing)
                return
            }
            if (!playing || wanted) return
            wanted = true
            // From the background the system may refuse; the next update while playing tries again.
            runCatching { context.startForegroundService(Intent(context, PlaybackService::class.java)) }
                .onFailure {
                    wanted = false
                    Log.w(TAG, "Couldn't start the playback service in the foreground", it)
                }
        }

        override fun detach() {
            wanted = false
            running?.detach()
        }

        override fun close() {
            detach()
            context.stopService(Intent(context, PlaybackService::class.java))
        }
    }

    private companion object {
        var notification: Notification? = null
        var id = 0
        var playing = false
        // Started (or starting) and not let go since.
        var wanted = false
        var running: PlaybackService? = null
    }
}

internal const val TAG = "Zen"

/**
 * Where a playing session's notification is in the foreground: Zen's PlaybackService, or a
 * service of the app's own. `show` with `playing` goes to the foreground (if it isn't) and keeps
 * the CPU and the Wi-Fi up; paused, it stays there without them until `detach`.
 */
internal interface ForegroundHost {
    fun show(id: Int, notification: Notification, playing: Boolean)
    fun detach()
    fun close()
}

/** A service of the app's own as the foreground host: no second service runs. */
internal class AppServiceHost(private val service: Service) : ForegroundHost {
    private val locks = PlaybackLocks(service)
    private var foreground = false

    override fun show(id: Int, notification: Notification, playing: Boolean) {
        if (!foreground && playing) foreground = startForegroundOf(service, id, notification)
        locks.hold(playing && foreground)
    }

    override fun detach() {
        locks.hold(false)
        if (!foreground) return
        foreground = false
        service.stopForeground(Service.STOP_FOREGROUND_DETACH)
    }

    override fun close() {
        locks.hold(false)
        foreground = false
        service.stopForeground(Service.STOP_FOREGROUND_REMOVE)
    }
}

/** Puts `service` in the foreground as media playback; false (and logged) if the system refuses. */
internal fun startForegroundOf(service: Service, id: Int, notification: Notification): Boolean =
    runCatching {
        if (Build.VERSION.SDK_INT >= 29) service.startForeground(id, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
        else service.startForeground(id, notification)
    }.onFailure { Log.w(TAG, "Couldn't put playback in the foreground", it) }.isSuccess

/** The CPU and the Wi-Fi kept up while it plays, for a stream (or a web view's player) to keep coming. */
internal class PlaybackLocks(context: Context) {
    private val cpu = context.getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "zen:playback")
    @Suppress("DEPRECATION")
    private val wifi = context.applicationContext.getSystemService(WifiManager::class.java).createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "zen:playback")

    fun hold(on: Boolean) {
        if (on) {
            if (!cpu.isHeld) cpu.acquire()
            if (!wifi.isHeld) wifi.acquire()
        } else {
            if (cpu.isHeld) cpu.release()
            if (wifi.isHeld) wifi.release()
        }
    }
}
