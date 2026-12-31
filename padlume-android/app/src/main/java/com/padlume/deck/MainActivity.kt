package com.padlume.deck

import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.gridlayout.widget.GridLayout
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainActivity : AppCompatActivity() {

    private lateinit var etServerHost: EditText
    private lateinit var btnConnect: Button
    private lateinit var btnUsbPreset: Button
    private lateinit var tvStatus: TextView
    private lateinit var deckGrid: GridLayout

    private val client = OkHttpClient()
    private var webSocket: WebSocket? = null
    private val mainHandler = Handler(Looper.getMainLooper())
    private var currentHost = "127.0.0.1:9527"
    private var shouldReconnect = false

    private val sensorValueViews = mutableMapOf<String, TextView>()
    private val clockViews = mutableListOf<TextView>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        setContentView(R.layout.activity_main)
        enableImmersiveMode()

        etServerHost = findViewById(R.id.etServerHost)
        btnConnect = findViewById(R.id.btnConnect)
        btnUsbPreset = findViewById(R.id.btnUsbPreset)
        tvStatus = findViewById(R.id.tvStatus)
        deckGrid = findViewById(R.id.deckGrid)

        btnUsbPreset.setOnClickListener {
            etServerHost.setText("127.0.0.1:9527")
            connectWebSocket("127.0.0.1:9527")
        }

        btnConnect.setOnClickListener {
            val host = etServerHost.text.toString().trim()
            if (host.isNotEmpty()) {
                connectWebSocket(host)
            }
        }

        startClockTicker()
    }

    private fun enableImmersiveMode() {
        @Suppress("DEPRECATION")
        window.decorView.systemUiVisibility = (
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                or View.SYSTEM_UI_FLAG_FULLSCREEN
                or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
            )
    }

    private fun connectWebSocket(host: String) {
        currentHost = host
        shouldReconnect = true
        webSocket?.close(1000, "Reconnecting")

        runOnUiThread {
            tvStatus.text = "Connecting..."
            tvStatus.setTextColor(Color.parseColor("#0C85FC"))
        }

        val request = Request.Builder().url("ws://$host/ws").build()
        webSocket = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) {
                runOnUiThread {
                    tvStatus.text = "Connected"
                    tvStatus.setTextColor(Color.parseColor("#03F1D8"))
                }
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                handleServerMessage(text)
            }

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                scheduleReconnect()
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                scheduleReconnect()
            }
        })
    }

    private fun scheduleReconnect() {
        runOnUiThread {
            tvStatus.text = "Offline"
            tvStatus.setTextColor(Color.parseColor("#9BAFC5"))
        }
        if (shouldReconnect) {
            mainHandler.removeCallbacksAndMessages("reconnect")
            mainHandler.postDelayed({ connectWebSocket(currentHost) }, 3000)
        }
    }

    private fun handleServerMessage(text: String) {
        try {
            val json = JSONObject(text)
            when (json.optString("type")) {
                "layout_update" -> {
                    val payload = json.getJSONObject("payload")
                    runOnUiThread { renderGridLayout(payload) }
                }
                "telemetry" -> {
                    runOnUiThread { updateTelemetry(json) }
                }
            }
        } catch (e: Exception) {
            e.printStackTrace()
        }
    }

    private fun renderGridLayout(layoutJson: JSONObject) {
        deckGrid.removeAllViews()
        sensorValueViews.clear()
        clockViews.clear()

        val gridObj = layoutJson.optJSONObject("grid")
        val cols = gridObj?.optInt("columns", 6) ?: 6
        val rows = gridObj?.optInt("rows", 4) ?: 4
        deckGrid.columnCount = cols
        deckGrid.rowCount = rows

        val widgets = layoutJson.optJSONArray("widgets") ?: return
        for (i in 0 until widgets.length()) {
            val w = widgets.getJSONObject(i)
            val id = w.getString("id")
            val type = w.getString("type")
            val x = w.getInt("x")
            val y = w.getInt("y")
            val spanW = w.getInt("w")
            val spanH = w.getInt("h")
            val config = w.optJSONObject("config") ?: JSONObject()
            val label = config.optString("label", type)
            val accentHex = config.optString("accent", "#03F1D8")

            val card = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER
                setPadding(12, 12, 12, 12)
                background = GradientDrawable().apply {
                    setColor(Color.parseColor("#192940"))
                    cornerRadius = 18f
                    setStroke(2, Color.parseColor("#2B3C54"))
                }
            }

            val titleView = TextView(this).apply {
                text = label
                setTextColor(Color.parseColor("#9BAFC5"))
                textSize = 11f
                gravity = Gravity.CENTER
            }

            val valueView = TextView(this).apply {
                setTextColor(Color.parseColor(accentHex))
                textSize = 18f
                typeface = Typeface.MONOSPACE
                gravity = Gravity.CENTER
                text = when (type) {
                    "clock" -> getCurrentTimeString()
                    "sensor_cpu_usage", "sensor_cpu_temp", "sensor_drive_rw" -> "--"
                    else -> "▶"
                }
            }

            card.addView(titleView)
            card.addView(valueView)

            if (type.startsWith("sensor_")) {
                sensorValueViews["${type}_$id"] = valueView
            } else if (type == "clock") {
                clockViews.add(valueView)
            }

            card.setOnClickListener {
                val actionMsg = JSONObject().apply {
                    put("type", "action")
                    put("widget_id", id)
                }
                webSocket?.send(actionMsg.toString())
            }

            val params = GridLayout.LayoutParams(
                GridLayout.spec(y, spanH, 1f),
                GridLayout.spec(x, spanW, 1f)
            ).apply {
                width = 0
                height = 0
                setMargins(6, 6, 6, 6)
            }

            deckGrid.addView(card, params)
        }
    }

    private fun updateTelemetry(json: JSONObject) {
        val cpuUsage = json.optDouble("cpu_usage", 0.0)
        val cpuTemp = if (json.isNull("cpu_temp")) null else json.optDouble("cpu_temp")
        val diskRead = json.optDouble("disk_read_mb", 0.0)
        val diskWrite = json.optDouble("disk_write_mb", 0.0)

        for ((key, tv) in sensorValueViews) {
            when {
                key.startsWith("sensor_cpu_usage_") -> tv.text = "${cpuUsage}%"
                key.startsWith("sensor_cpu_temp_") -> tv.text = if (cpuTemp != null) "${cpuTemp}°C" else "N/A"
                key.startsWith("sensor_drive_rw_") -> tv.text = "R:${diskRead}\nW:${diskWrite}"
            }
        }
    }

    private fun getCurrentTimeString(): String {
        return SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date())
    }

    private fun startClockTicker() {
        mainHandler.postDelayed(object : Runnable {
            override fun run() {
                val now = getCurrentTimeString()
                clockViews.forEach { it.text = now }
                mainHandler.postDelayed(this, 10000)
            }
        }, 10000)
    }

    override fun onDestroy() {
        shouldReconnect = false
        webSocket?.close(1000, "Activity destroyed")
        super.onDestroy()
    }
}
