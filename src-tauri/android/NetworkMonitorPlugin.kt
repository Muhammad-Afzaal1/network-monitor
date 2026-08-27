package com.afzaa.network_monitor

import android.app.Activity
import android.net.TrafficStats
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import app.tauri.plugin.Invoke

@TauriPlugin
class NetworkMonitorPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun get_traffic_totals(invoke: Invoke) {
        try {
            val rx = TrafficStats.getTotalRxBytes()
            val tx = TrafficStats.getTotalTxBytes()
            val result = JSObject()
            // TrafficStats returns -1 when a counter is unavailable.
            result.put("rx", if (rx < 0) 0L else rx)
            result.put("tx", if (tx < 0) 0L else tx)
            invoke.resolve(result)
        } catch (e: Exception) {
            val result = JSObject()
            result.put("rx", 0L)
            result.put("tx", 0L)
            invoke.resolve(result)
        }
    }
}
