package com.padlume.deck

import android.content.Context
import android.content.Intent
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.SeekBar
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import androidx.gridlayout.widget.GridLayout
import okhttp3.Call
import okhttp3.Callback
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.TimeUnit

class MainActivity : AppCompatActivity() {

    private lateinit var etServerIp: EditText
    private lateinit var etServerPort: EditText
    private lateinit var btnConnect: Button
    private lateinit var btnUsbPreset: Button
    private lateinit var tvStatus: TextView
    private lateinit var deckGrid: GridLayout

    private val client = OkHttpClient.Builder()
        .pingInterval(15, TimeUnit.SECONDS)
        .build()
    private var webSocket: WebSocket? = null
    private val mainHandler = Handler(Looper.getMainLooper())
    private var currentHost = "127.0.0.1:9527"
    private var shouldReconnect = false
    private var lastLayoutStr: String? = null
    private val reconnectRunnable = Runnable { connectWebSocket(currentHost) }

    private val sensorValueViews = mutableMapOf<String, TextView>()
    private val sensorSparklines = mutableMapOf<String, SparklineView>()
    private val volumeSeekBars = mutableListOf<SeekBar>()
    private var isUserDraggingVolume = false
    private val clockViews = mutableListOf<Pair<TextView, String>>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        setContentView(R.layout.activity_main)
        enableImmersiveMode()

        etServerIp = findViewById(R.id.etServerIp)
        etServerPort = findViewById(R.id.etServerPort)

        val prefs = getSharedPreferences("padlume_prefs", MODE_PRIVATE)
        val savedIp = prefs.getString("last_ip", "127.0.0.1") ?: "127.0.0.1"
        val savedPort = prefs.getString("last_port", "9527") ?: "9527"
        etServerIp.setText(savedIp)
        etServerPort.setText(savedPort)
        btnConnect = findViewById(R.id.btnConnect)
        btnUsbPreset = findViewById(R.id.btnUsbPreset)
        tvStatus = findViewById(R.id.tvStatus)
        deckGrid = findViewById(R.id.deckGrid)

        val connectionBar = findViewById<LinearLayout>(R.id.connectionBar)
        val btnHideBar = findViewById<Button>(R.id.btnHideBar)
        val btnShowBar = findViewById<Button>(R.id.btnShowBar)

        btnHideBar.setOnClickListener {
            connectionBar.visibility = View.GONE
            btnShowBar.visibility = View.VISIBLE
        }
        btnShowBar.setOnClickListener {
            connectionBar.visibility = View.VISIBLE
            btnShowBar.visibility = View.GONE
        }

        btnUsbPreset.setOnClickListener {
            etServerIp.setText("127.0.0.1")
            etServerPort.setText("9527")
            connectWebSocket("127.0.0.1:9527")
        }

        btnConnect.setOnClickListener {
            val ip = etServerIp.text.toString().trim()
            val port = etServerPort.text.toString().trim().ifEmpty { "9527" }
            if (ip.isNotEmpty()) {
                connectWebSocket("$ip:$port")
            }
        }

        findViewById<Button>(R.id.btnUpdate).setOnClickListener {
            downloadAndInstallApk()
        }

        startClockTicker()
        connectWebSocket("$savedIp:$savedPort")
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
        mainHandler.removeCallbacks(reconnectRunnable)
        webSocket?.close(1000, "Reconnecting")

        runOnUiThread {
            tvStatus.text = "Connecting..."
            tvStatus.setTextColor(Color.parseColor("#0C85FC"))
        }

        val request = Request.Builder().url("ws://$host/ws").build()
        webSocket = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) {
                val parts = currentHost.split(":")
                if (parts.size == 2) {
                    getSharedPreferences("padlume_prefs", MODE_PRIVATE).edit()
                        .putString("last_ip", parts[0])
                        .putString("last_port", parts[1])
                        .apply()
                }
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
            mainHandler.removeCallbacks(reconnectRunnable)
            mainHandler.postDelayed(reconnectRunnable, 3000)
        }
    }

    private fun handleServerMessage(text: String) {
        try {
            val json = JSONObject(text)
            when (json.optString("type")) {
                "layout_update" -> {
                    val payload = json.getJSONObject("payload")
                    val payloadStr = payload.toString()
                    if (payloadStr != lastLayoutStr) {
                        lastLayoutStr = payloadStr
                        runOnUiThread { renderGridLayout(payload) }
                    }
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
        sensorSparklines.clear()
        volumeSeekBars.clear()
        clockViews.clear()

        val gridObj = layoutJson.optJSONObject("grid")
        val cols = gridObj?.optInt("columns", 6) ?: 6
        val rows = gridObj?.optInt("rows", 4) ?: 4
        val widgets = layoutJson.optJSONArray("widgets") ?: return

        var maxCols = cols
        var maxRows = rows
        for (i in 0 until widgets.length()) {
            val w = widgets.getJSONObject(i)
            maxCols = maxOf(maxCols, w.getInt("x") + w.getInt("w"))
            maxRows = maxOf(maxRows, w.getInt("y") + w.getInt("h"))
        }
        deckGrid.columnCount = maxCols
        deckGrid.rowCount = maxRows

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
            val fontSize = config.optDouble("font_size", 18.0).toFloat()
            val displayMode = config.optString("display_mode", "value")
            val clockMode = config.optString("clock_mode", "clock_date")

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
                textSize = if (displayMode == "graph") (fontSize - 4f).coerceAtLeast(12f) else fontSize
                typeface = Typeface.MONOSPACE
                gravity = Gravity.CENTER
                text = when (type) {
                    "clock" -> getCurrentTimeString(clockMode)
                    "shortcut_app" -> "🚀"
                    "hotkey" -> "⌨"
                    "audio_switch" -> "🔊"
                    "audio_mute" -> "🔇"
                    "media_play_pause" -> "⏯"
                    "media_next" -> "⏭"
                    "media_prev" -> "⏮"
                    "power_lock" -> "🔒"
                    "power_sleep" -> "🌙"
                    "snippet" -> "📋"
                    "timer" -> "⏱"
                    else -> if (type.startsWith("sensor_")) "--" else "▶"
                }
            }

            card.addView(titleView)
            if (type == "volume_slider") {
                val seekBar = SeekBar(this).apply {
                    max = 100
                    progress = 50
                    setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                        override fun onProgressChanged(sb: SeekBar?, progress: Int, fromUser: Boolean) {
                            if (fromUser) {
                                val msg = JSONObject().apply {
                                    put("type", "set_volume")
                                    put("value", progress)
                                }
                                webSocket?.send(msg.toString())
                            }
                        }
                        override fun onStartTrackingTouch(sb: SeekBar?) { isUserDraggingVolume = true }
                        override fun onStopTrackingTouch(sb: SeekBar?) { isUserDraggingVolume = false }
                    })
                }
                volumeSeekBars.add(seekBar)
                card.addView(seekBar)
            } else {
                card.addView(valueView)
                if (type.startsWith("sensor_") && displayMode == "graph") {
                    val spark = SparklineView(this, Color.parseColor(accentHex)).apply {
                        layoutParams = LinearLayout.LayoutParams(
                            LinearLayout.LayoutParams.MATCH_PARENT,
                            0,
                            1f
                        )
                    }
                    card.addView(spark)
                    sensorSparklines["${type}_$id"] = spark
                }
            }

            if (type.startsWith("sensor_")) {
                sensorValueViews["${type}_$id"] = valueView
            } else if (type == "clock") {
                clockViews.add(Pair(valueView, clockMode))
            }

            card.setOnClickListener {
                val actionMsg = JSONObject().apply {
                    put("type", "action")
                    put("widget_id", id)
                }
                webSocket?.send(actionMsg.toString())
            }

            val params = GridLayout.LayoutParams(
                GridLayout.spec(y, spanH, GridLayout.FILL, spanH.toFloat()),
                GridLayout.spec(x, spanW, GridLayout.FILL, spanW.toFloat())
            ).apply {
                width = 0
                height = 0
                setMargins(6, 6, 6, 6)
            }

            deckGrid.addView(card, params)
        }
    }

    private fun updateTelemetry(json: JSONObject) {
        if (!json.isNull("master_volume") && !isUserDraggingVolume) {
            val vol = json.optInt("master_volume", 50)
            volumeSeekBars.forEach { it.progress = vol }
        }
        val cpuUsage = json.optDouble("cpu_usage", 0.0)
        val cpuTemp = if (json.isNull("cpu_temp")) null else json.optDouble("cpu_temp")
        val cpuClock = json.optLong("cpu_clock_mhz", 0)
        val ramPct = json.optDouble("ram_usage_pct", 0.0)
        val ramUsed = json.optDouble("ram_used_gb", 0.0)
        val ramTotal = json.optDouble("ram_total_gb", 0.0)
        val gpuTemp = if (json.isNull("gpu_temp")) null else json.optDouble("gpu_temp")
        val gpuUsage = if (json.isNull("gpu_usage")) null else json.optDouble("gpu_usage")
        val diskRead = json.optDouble("disk_read_mb", 0.0)
        val diskWrite = json.optDouble("disk_write_mb", 0.0)
        val netDown = json.optDouble("net_down_mb", 0.0)
        val netUp = json.optDouble("net_up_mb", 0.0)

        for ((key, tv) in sensorValueViews) {
            var numVal: Float? = null
            when {
                key.startsWith("sensor_cpu_usage_") -> {
                    numVal = cpuUsage.toFloat()
                    tv.text = "${cpuUsage}%"
                }
                key.startsWith("sensor_cpu_temp_") -> {
                    numVal = cpuTemp?.toFloat()
                    tv.text = if (cpuTemp != null) "${cpuTemp}°C" else "N/A"
                }
                key.startsWith("sensor_cpu_clock_") -> {
                    numVal = cpuClock.toFloat()
                    tv.text = "${cpuClock} MHz"
                }
                key.startsWith("sensor_ram_") -> {
                    numVal = ramPct.toFloat()
                    tv.text = "${ramUsed}/${ramTotal}G\n(${ramPct}%)"
                }
                key.startsWith("sensor_gpu_temp_") -> {
                    numVal = gpuTemp?.toFloat()
                    tv.text = if (gpuTemp != null) "${gpuTemp}°C" else "N/A"
                }
                key.startsWith("sensor_gpu_usage_") -> {
                    numVal = gpuUsage?.toFloat()
                    tv.text = if (gpuUsage != null) "${gpuUsage}%" else "N/A"
                }
                key.startsWith("sensor_drive_rw_") -> {
                    numVal = (diskRead + diskWrite).toFloat()
                    tv.text = "R:${diskRead}\nW:${diskWrite}"
                }
                key.startsWith("sensor_net_") -> {
                    numVal = (netDown + netUp).toFloat()
                    tv.text = "↓${netDown}\n↑${netUp}"
                }
            }
            if (numVal != null) {
                sensorSparklines[key]?.addPoint(numVal)
            }
        }
    }

    private fun getCurrentTimeString(mode: String = "clock_date"): String {
        val time = SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date())
        val date = SimpleDateFormat("EEE, MMM d", Locale.US).format(Date()).uppercase(Locale.US)
        return when (mode) {
            "clock_only" -> time
            "date_only" -> date
            else -> "$time\n$date"
        }
    }

    private fun startClockTicker() {
        mainHandler.postDelayed(object : Runnable {
            override fun run() {
                clockViews.forEach { (tv, mode) -> tv.text = getCurrentTimeString(mode) }
                mainHandler.postDelayed(this, 10000)
            }
        }, 10000)
    }

    private fun downloadAndInstallApk() {
        val ip = etServerIp.text.toString().trim()
        val port = etServerPort.text.toString().trim().ifEmpty { "9527" }
        val url = "http://$ip:$port/PADLUME.apk"
        Toast.makeText(this, "Downloading update...", Toast.LENGTH_SHORT).show()

        val req = Request.Builder().url(url).build()
        client.newCall(req).enqueue(object : Callback {
            override fun onFailure(call: Call, e: java.io.IOException) {
                runOnUiThread {
                    Toast.makeText(this@MainActivity, "Update failed: ${e.message}", Toast.LENGTH_LONG).show()
                }
            }

            override fun onResponse(call: Call, response: Response) {
                if (!response.isSuccessful) {
                    runOnUiThread {
                        Toast.makeText(this@MainActivity, "APK not found on PC", Toast.LENGTH_SHORT).show()
                    }
                    return
                }
                val apkFile = File(cacheDir, "PADLUME.apk")
                response.body?.byteStream()?.use { input ->
                    FileOutputStream(apkFile).use { output ->
                        input.copyTo(output)
                    }
                }
                runOnUiThread {
                    val uri: Uri = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                        FileProvider.getUriForFile(this@MainActivity, "$packageName.fileprovider", apkFile)
                    } else {
                        Uri.fromFile(apkFile)
                    }
                    val intent = Intent(Intent.ACTION_VIEW).apply {
                        setDataAndType(uri, "application/vnd.android.package-archive")
                        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    }
                    startActivity(intent)
                }
            }
        })
    }

    override fun onDestroy() {
        shouldReconnect = false
        webSocket?.close(1000, "Activity destroyed")
        super.onDestroy()
    }
}

class SparklineView(context: Context, private val accentColor: Int) : View(context) {
    private val points = mutableListOf<Float>()
    private val linePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = accentColor
        strokeWidth = 4f
        style = Paint.Style.STROKE
    }
    private val fillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(50, Color.red(accentColor), Color.green(accentColor), Color.blue(accentColor))
        style = Paint.Style.FILL
    }
    private val linePath = Path()
    private val fillPath = Path()

    fun addPoint(value: Float) {
        points.add(value)
        if (points.size > 30) points.removeAt(0)
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (points.size < 2) return
        val w = width.toFloat()
        val h = height.toFloat()
        val maxVal = maxOf(100f, points.maxOrNull() ?: 100f)
        val step = w / (points.size - 1)

        linePath.reset()
        fillPath.reset()

        points.forEachIndexed { i, v ->
            val x = i * step
            val y = h - (v / maxVal) * (h - 8f) - 4f
            if (i == 0) {
                linePath.moveTo(x, y)
                fillPath.moveTo(x, h)
                fillPath.lineTo(x, y)
            } else {
                linePath.lineTo(x, y)
                fillPath.lineTo(x, y)
            }
        }
        fillPath.lineTo(w, h)
        fillPath.close()

        canvas.drawPath(fillPath, fillPaint)
        canvas.drawPath(linePath, linePaint)
    }
}
