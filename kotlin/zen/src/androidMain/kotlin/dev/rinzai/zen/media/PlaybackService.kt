package dev.rinzai.zen.media

import android.app.Notification
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.net.wifi.WifiManager
import android.os.IBinder
import android.os.PowerManager

/**
 * Keeps the app running while a MediaSession plays, as a foreground media playback service: with
 * the screen off or the app in the background, the system doesn't stop or freeze it. It shows the
 * session's notification; paused, it stops, and the notification stays, to be swiped away.
 */
class PlaybackService : Service() {
    // The CPU and the Wi-Fi stay up while it plays, for a stream (or a web view's player) to keep coming.
    private val cpu by lazy { getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "zen:playback") }
    @Suppress("DEPRECATION")
    private val wifi by lazy { getSystemService(WifiManager::class.java).createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "zen:playback") }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        // Started, it must go to the foreground, even if it has been paused since.
        val shown = notification ?: return START_NOT_STICKY.also { stopSelf() }
        if (Build.VERSION.SDK_INT >= 29) startForeground(id, shown, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
        else startForeground(id, shown)
        running = this
        if (!playing) pause()
        else {
            if (!cpu.isHeld) cpu.acquire()
            if (!wifi.isHeld) wifi.acquire()
        }
        return START_NOT_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) = pause()

    // Detached first, the notification stays, to be swiped away or played from again.
    private fun pause() {
        stopForeground(STOP_FOREGROUND_DETACH)
        stopSelf()
    }

    override fun onDestroy() {
        if (cpu.isHeld) cpu.release()
        if (wifi.isHeld) wifi.release()
        if (running === this) running = null
        super.onDestroy()
    }

    internal companion object {
        private var notification: Notification? = null
        private var id = 0
        private var playing = false
        private var running: PlaybackService? = null

        /** Playing: runs in the foreground with this notification. */
        fun play(context: Context, id: Int, notification: Notification) {
            this.id = id
            this.notification = notification
            // Already in the foreground: posting the notification under its id updated it.
            if (playing) return
            playing = true
            // Starting from the background isn't always allowed; the notification is posted either way.
            runCatching { context.startForegroundService(Intent(context, PlaybackService::class.java)) }
        }

        /** Paused or gone: the service stops. */
        fun stop(context: Context) {
            if (!playing) return
            playing = false
            running?.pause()
        }
    }
}
