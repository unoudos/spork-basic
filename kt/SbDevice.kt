// Generado por `spk`. No lo edites a mano.
// GPS, vibración y segundo plano de `os.*` en Android. Los permisos del manifiesto los pone `spk` según lo que use el programa.
package app.spork

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.media.AudioAttributes
import android.os.Build
import android.os.Bundle
import android.os.HandlerThread
import android.os.IBinder
import android.os.PowerManager
import android.os.VibrationEffect
import android.os.Vibrator
import android.util.Log

object SbDevice {
    private var activity: Activity? = null
    private var listener: LocationListener? = null
    private val thread by lazy { HandlerThread("sb-gps").apply { start() } }

    fun install(a: Activity) {
        activity = a
        SbOs.gpsStart = ::gpsStart
        SbOs.gpsStop = ::gpsStop
        SbOs.vibrate = ::vibrate
        SbOs.background = ::background
    }

    private fun has(c: Context, p: String) = c.checkSelfPermission(p) == PackageManager.PERMISSION_GRANTED

    // Se llama desde el hilo del programa: pide el permiso y espera la respuesta
    private fun ask(perms: Array<String>, needed: String): Boolean {
        val a = activity ?: return false
        if (has(a, needed)) return true
        a.runOnUiThread { a.requestPermissions(perms, 4711) }
        val t0 = System.currentTimeMillis()
        var dialog = false
        while (!has(a, needed)) {
            Thread.sleep(100)
            if (!a.hasWindowFocus()) dialog = true
            else if (dialog || System.currentTimeMillis() - t0 > 3000) break    // contestado, o Android ya no pregunta
            if (System.currentTimeMillis() - t0 > 120_000) break
        }
        return has(a, needed)
    }

    private fun askLocation() = ask(
        arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION),
        Manifest.permission.ACCESS_FINE_LOCATION)

    @SuppressLint("MissingPermission")
    @Synchronized private fun gpsStart(): Boolean {
        val a = activity ?: return false
        if (listener != null) return true
        if (!askLocation()) return false
        val lm = a.getSystemService(Context.LOCATION_SERVICE) as LocationManager
        if (!lm.isProviderEnabled(LocationManager.GPS_PROVIDER)) return false
        val l = object : LocationListener {
            override fun onLocationChanged(p: Location) {
                while (SbOs.points.size >= 3600) SbOs.points.poll()
                val vel = if (p.hasSpeed()) p.speed.toDouble() else -1.0
                SbOs.points.add("{\"lat\":${p.latitude},\"lon\":${p.longitude},\"vel\":$vel,\"precision\":${p.accuracy.toDouble()},\"hora\":${p.time / 1000.0}}")
            }
            override fun onProviderEnabled(provider: String) {}
            override fun onProviderDisabled(provider: String) {}
            @Deprecated("Deprecated in Java")
            override fun onStatusChanged(provider: String?, status: Int, extras: Bundle?) {}
        }
        lm.requestLocationUpdates(LocationManager.GPS_PROVIDER, 1000L, 0f, l, thread.looper)
        listener = l
        return true
    }

    @Synchronized private fun gpsStop() {
        val l = listener ?: return
        val a = activity ?: return
        (a.getSystemService(Context.LOCATION_SERVICE) as LocationManager).removeUpdates(l)
        listener = null
        SbOs.points.clear()
    }

    @Suppress("DEPRECATION")
    private fun vibrate(ms: Long) {
        val v = activity?.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator ?: return
        if (ms <= 0) { v.cancel(); return }
        // como alarma: una vibración normal se ignora cuando la app no está a la vista
        try {
            v.vibrate(VibrationEffect.createOneShot(ms.coerceAtMost(10_000), VibrationEffect.DEFAULT_AMPLITUDE),
                AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_ALARM).build())
        } catch (e: SecurityException) { Log.w("spork", "falta el permiso de vibrar: añade `#@perm vibrar`") }
    }

    private fun background(on: Boolean): Boolean {
        val a = activity ?: return false
        val service = Intent(a, SbService::class.java)
        if (!on) { SbOs.inBackground = false; a.stopService(service); return true }
        if (SbOs.inBackground) return true
        if (!askLocation()) return false                   // Android 14 no arranca un servicio de ubicación sin él
        // sin permiso de notificaciones el servicio funciona igual, solo que no se ve el aviso
        if (Build.VERSION.SDK_INT >= 33) ask(arrayOf(Manifest.permission.POST_NOTIFICATIONS), Manifest.permission.POST_NOTIFICATIONS)
        return try {
            a.startForegroundService(service)
            SbOs.inBackground = true
            true
        } catch (e: Exception) { Log.w("spork", "no puedo pasar a segundo plano: ${e.message}"); false }
    }
}

// No hace nada por sí mismo: mantiene viva la app (y la CPU) para que el programa siga con la pantalla apagada
class SbService : Service() {
    private var lock: PowerManager.WakeLock? = null
    override fun onBind(i: Intent?): IBinder? = null

    @SuppressLint("WakelockTimeout")
    override fun onStartCommand(i: Intent?, flags: Int, startId: Int): Int {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.createNotificationChannel(NotificationChannel("sb", "En marcha", NotificationManager.IMPORTANCE_LOW))
        val open = packageManager.getLaunchIntentForPackage(packageName)
        val n = Notification.Builder(this, "sb")
            .setContentTitle(applicationInfo.loadLabel(packageManager))
            .setContentText("En marcha")
            .setSmallIcon(android.R.drawable.ic_menu_mylocation)
            .setContentIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE))
            .setOngoing(true)
            .build()
        try {
            if (Build.VERSION.SDK_INT >= 29) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION)
            else startForeground(1, n)
            if (lock == null) lock = (getSystemService(Context.POWER_SERVICE) as PowerManager)
                .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "spk:fondo").apply { acquire() }
        } catch (e: Exception) { Log.w("spork", "servicio: ${e.message}"); SbOs.inBackground = false; stopSelf() }
        return START_NOT_STICKY
    }

    // quitar la app de las recientes la cierra del todo
    override fun onTaskRemoved(rootIntent: Intent?) {
        stopSelf()
        android.os.Process.killProcess(android.os.Process.myPid())
    }

    override fun onDestroy() {
        lock?.let { if (it.isHeld) it.release() }
        lock = null
        super.onDestroy()
    }
}
