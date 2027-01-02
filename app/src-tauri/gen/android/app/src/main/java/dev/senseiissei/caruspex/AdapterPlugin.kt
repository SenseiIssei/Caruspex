// The ways to the adapter that only Android's Java side can open: classic
// Bluetooth (the serial port profile of most ELM327 dongles), Bluetooth LE
// adapters over GATT and USB serial adapters on an OTG cable. The Rust side
// (src-tauri/src/android.rs) turns an open link into a
// caruspex_link::Transport: write, read with a timeout, flush, close, the
// bytes travel as base64. For Bluetooth LE the Rust side also decides which
// characteristics to use and whether the device is an OBD adapter at all;
// nothing is written to a device before it said so (bleSetup). Also here: the runtime
// permissions for Bluetooth, binding the process to the WLAN of a WLAN
// adapter, and reading and writing the files the system file dialog hands
// out (content:// addresses).
package dev.senseiissei.caruspex

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.PendingIntent
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.bluetooth.BluetoothSocket
import android.bluetooth.BluetoothStatusCodes
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.graphics.Color
import android.hardware.usb.UsbDevice
import android.hardware.usb.UsbManager
import android.location.LocationManager
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.Uri
import android.os.Build
import android.os.Process
import android.os.SystemClock
import android.provider.OpenableColumns
import android.provider.Settings
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import android.speech.tts.Voice
import android.util.Base64
import android.view.View
import android.view.WindowManager
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.ProcessLifecycleOwner
import androidx.core.content.IntentCompat
import androidx.core.location.LocationManagerCompat
import androidx.core.view.WindowCompat
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.hoho.android.usbserial.driver.FtdiSerialDriver
import com.hoho.android.usbserial.driver.UsbSerialPort
import com.hoho.android.usbserial.driver.UsbSerialProber
import com.hoho.android.usbserial.util.SerialInputOutputManager
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.util.Locale
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.locks.LockSupport

@InvokeArg
class FileArgs {
  var path: String = ""
}

@InvokeArg
class LinkArgs {
  var id: Int = 0
}

@InvokeArg
class WriteArgs {
  var id: Int = 0
  var data: String = ""
}

@InvokeArg
class ReadArgs {
  var id: Int = 0
  var timeout: Long = 0
}

@InvokeArg
class BluetoothArgs {
  var address: String = ""
}

@InvokeArg
class BleScanArgs {
  var timeout: Long = 8000
}

@InvokeArg
class ScreenArgs {
  var on: Boolean = false
}

@InvokeArg
class BackgroundServiceArgs {
  var active: Boolean = false
  var title: String = ""
  var body: String = ""
  var channelName: String = ""
}

@InvokeArg
class SpeakArgs {
  var language: String = "en"
  var text: String = ""
}

@InvokeArg
class BarsArgs {
  var light: Boolean = false
  var color: String = "#0a0c11"
}

@InvokeArg
class BleConnectArgs {
  var address: String = ""
  var timeout: Long = 15000
}

@InvokeArg
class BleSetupArgs {
  var id: Int = 0
  var service: Int = 0
  var notify: Int = 0
  var write: Int = 0
  var noResponse: Boolean = false
  var indicate: Boolean = false
  var mtu: Int = 517
  /** How long Android's pairing question may stay open. */
  var pairing: Long = 30000
}

@InvokeArg
class UsbArgs {
  var device: String = ""
  var baud: Int = 38400
  // A KKL cable: single bytes have to come through at once.
  var kline: Boolean = false
}

@InvokeArg
class UsbLineArgs {
  var id: Int = 0
  var baud: Int = 9600
  var even: Boolean = false
}

@InvokeArg
class UsbBreakArgs {
  var id: Int = 0
  var on: Boolean = false
}

/** Switches of the break line: when, in microseconds, and whether it goes low. */
@InvokeArg
class UsbClockArgs {
  var id: Int = 0
  var at: LongArray = LongArray(0)
  var low: BooleanArray = BooleanArray(0)
  var total: Long = 0
}

@InvokeArg
class WifiArgs {
  var on: Boolean = false
}

@InvokeArg
class UriArgs {
  var uri: String = ""
  var data: String = ""
}

/** Received bytes, waited for with a timeout. */
private class Inbox {
  private val lock = Object()
  private val buffer = ByteArrayOutputStream()
  @Volatile var closed = false

  fun put(bytes: ByteArray, count: Int) {
    synchronized(lock) {
      buffer.write(bytes, 0, count)
      lock.notifyAll()
    }
  }

  /** Whatever is there, or the first bytes within the timeout. */
  fun take(timeoutMs: Long): ByteArray {
    // Not the time of day: the phone may set its clock back while this waits.
    val deadline = SystemClock.elapsedRealtime() + timeoutMs.coerceAtLeast(1)
    synchronized(lock) {
      while (buffer.size() == 0 && !closed) {
        val left = deadline - SystemClock.elapsedRealtime()
        if (left <= 0) break
        lock.wait(left)
      }
      val out = buffer.toByteArray()
      buffer.reset()
      return out
    }
  }

  /** Forgets what is there and says how much it was. */
  fun clear(): Int = synchronized(lock) { buffer.size().also { buffer.reset() } }

  fun close() {
    synchronized(lock) {
      closed = true
      lock.notifyAll()
    }
  }
}

private abstract class Link {
  val inbox = Inbox()
  abstract fun write(data: ByteArray): Boolean
  abstract fun close()
}

/** A classic Bluetooth serial port; a thread reads into the inbox. */
private class BluetoothLink(private val socket: BluetoothSocket) : Link() {
  private val output: OutputStream = socket.outputStream
  private val input: InputStream = socket.inputStream
  private val reader = Thread {
    val chunk = ByteArray(512)
    try {
      while (true) {
        val n = input.read(chunk)
        if (n < 0) break
        if (n > 0) inbox.put(chunk, n)
      }
    } catch (_: Exception) {
      // The socket was closed.
    }
    inbox.close()
  }

  init {
    reader.isDaemon = true
    reader.name = "caruspex-bt-read"
    reader.start()
  }

  override fun write(data: ByteArray): Boolean =
    try {
      output.write(data)
      output.flush()
      true
    } catch (_: Exception) {
      false
    }

  override fun close() {
    try { socket.close() } catch (_: Exception) {}
    inbox.close()
  }
}

/**
 * A Bluetooth LE adapter over GATT. connect() only connects and reads the
 * services; writing is possible after setup(), which the Rust side calls
 * only for a device it recognised as an OBD adapter. Notifications go into
 * the inbox like the bytes of a serial port.
 */
@SuppressLint("MissingPermission")
private class BleLink : Link() {
  @Volatile var gatt: BluetoothGatt? = null
  @Volatile var mtu = 23
  @Volatile private var gone = false
  @Volatile private var ready = false
  @Volatile private var servicesOk = false
  @Volatile private var writeOk = false
  @Volatile private var descriptorStatus = BluetoothGatt.GATT_SUCCESS
  @Volatile private var notifyChar: BluetoothGattCharacteristic? = null
  private var writeChar: BluetoothGattCharacteristic? = null
  private var writeType = BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT
  private val connected = CountDownLatch(1)
  private val discovered = CountDownLatch(1)
  // One GATT operation at a time: Android refuses a second one while the
  // first is still running, so each waits for its callback.
  @Volatile private var pending: CountDownLatch? = null
  private val writeLock = Object()

  val callback = object : BluetoothGattCallback() {
    override fun onConnectionStateChange(g: BluetoothGatt, status: Int, newState: Int) {
      if (newState == BluetoothProfile.STATE_CONNECTED && status == BluetoothGatt.GATT_SUCCESS) {
        connected.countDown()
      } else if (newState == BluetoothProfile.STATE_DISCONNECTED || status != BluetoothGatt.GATT_SUCCESS) {
        gone = true
        inbox.close()
        connected.countDown()
        discovered.countDown()
        pending?.countDown()
      }
    }

    override fun onServicesDiscovered(g: BluetoothGatt, status: Int) {
      servicesOk = status == BluetoothGatt.GATT_SUCCESS
      discovered.countDown()
    }

    override fun onMtuChanged(g: BluetoothGatt, value: Int, status: Int) {
      if (status == BluetoothGatt.GATT_SUCCESS) mtu = value
      pending?.countDown()
    }

    override fun onDescriptorWrite(g: BluetoothGatt, d: BluetoothGattDescriptor, status: Int) {
      descriptorStatus = status
      pending?.countDown()
    }

    override fun onCharacteristicWrite(g: BluetoothGatt, c: BluetoothGattCharacteristic, status: Int) {
      writeOk = status == BluetoothGatt.GATT_SUCCESS
      pending?.countDown()
    }

    // Android 13 and newer hand the value over here and do not call the
    // older variant below.
    override fun onCharacteristicChanged(g: BluetoothGatt, c: BluetoothGattCharacteristic, value: ByteArray) {
      received(c, value)
    }

    @Deprecated("Android 12 and older")
    @Suppress("DEPRECATION")
    override fun onCharacteristicChanged(g: BluetoothGatt, c: BluetoothGattCharacteristic) {
      received(c, c.value ?: return)
    }
  }

  private fun received(c: BluetoothGattCharacteristic, value: ByteArray) {
    val wanted = notifyChar ?: return
    if (c.uuid == wanted.uuid && c.instanceId == wanted.instanceId) inbox.put(value, value.size)
  }

  /** Starts one GATT operation and waits for its callback. */
  private fun await(timeoutMs: Long, start: () -> Boolean): Boolean {
    val latch = CountDownLatch(1)
    pending = latch
    if (!start()) return false
    return latch.await(timeoutMs, TimeUnit.MILLISECONDS) && !gone
  }

  // The newer form of connectGatt does not exist on the oldest Android
  // versions the app runs on.
  @Suppress("DEPRECATION")
  fun connect(context: Context, device: BluetoothDevice, timeoutMs: Long) {
    gatt = device.connectGatt(context, false, callback, BluetoothDevice.TRANSPORT_LE)
      ?: throw IllegalStateException("connect")
    if (!connected.await(timeoutMs, TimeUnit.MILLISECONDS) || gone) throw IllegalStateException("connect")
    if (gatt?.discoverServices() != true) throw IllegalStateException("services")
    if (!discovered.await(10, TimeUnit.SECONDS) || gone || !servicesOk) throw IllegalStateException("services")
  }

  /** The services with their characteristics, in the order the indices of setup() count. */
  fun services(): JSArray {
    val list = JSArray()
    for (service in gatt?.services.orEmpty()) {
      val chars = JSArray()
      for (c in service.characteristics) {
        val item = JSObject()
        item.put("uuid", c.uuid.toString())
        item.put("properties", c.properties)
        chars.put(item)
      }
      val item = JSObject()
      item.put("uuid", service.uuid.toString())
      item.put("characteristics", chars)
      list.put(item)
    }
    return list
  }

  @Suppress("DEPRECATION")
  fun setup(args: BleSetupArgs) {
    val g = gatt ?: throw IllegalStateException("connect")
    val service = g.services.getOrNull(args.service) ?: throw IllegalStateException("services")
    val answers = service.characteristics.getOrNull(args.notify) ?: throw IllegalStateException("services")
    val commands = service.characteristics.getOrNull(args.write) ?: throw IllegalStateException("services")
    // A larger MTU first: answers of 20 bytes per notification are slow.
    // Without it the 23 bytes every device knows stay.
    await(3000) { g.requestMtu(args.mtu) }
    notifyChar = answers
    g.setCharacteristicNotification(answers, true)
    val cccd = answers.getDescriptor(CCCD)
    if (cccd != null) {
      val value = if (args.indicate) {
        BluetoothGattDescriptor.ENABLE_INDICATION_VALUE
      } else {
        BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE
      }
      switchOn(g, args.pairing) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
          g.writeDescriptor(cccd, value) == BluetoothStatusCodes.SUCCESS
        } else {
          cccd.value = value
          g.writeDescriptor(cccd)
        }
      }
    }
    if (gone) throw IllegalStateException("connect")
    writeChar = commands
    writeType = if (args.noResponse) {
      BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE
    } else {
      BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT
    }
    ready = true
  }

  /**
   * Writes the descriptor that switches the answers on. Like on the desktop
   * the adapter is usable even if the confirmation does not come in time.
   * An adapter that has to be paired (OBDLink CX) makes Android show its
   * pairing question here: then this waits until it is answered.
   */
  private fun switchOn(g: BluetoothGatt, pairingMs: Long, start: () -> Boolean) {
    descriptorStatus = BluetoothGatt.GATT_SUCCESS
    val latch = CountDownLatch(1)
    pending = latch
    if (!start()) return
    var answered = latch.await(3000, TimeUnit.MILLISECONDS)
    var asked = false
    val until = SystemClock.elapsedRealtime() + pairingMs
    while (!answered && !gone && g.device.bondState == BluetoothDevice.BOND_BONDING &&
      SystemClock.elapsedRealtime() < until
    ) {
      asked = true
      answered = latch.await(500, TimeUnit.MILLISECONDS)
    }
    if (asked) {
      if (g.device.bondState != BluetoothDevice.BOND_BONDED) throw IllegalStateException("pairing")
      // Paired: Android now sends the write it had held back.
      if (!answered) latch.await(3000, TimeUnit.MILLISECONDS)
    }
    if (descriptorStatus in NOT_PAIRED) throw IllegalStateException("pairing")
  }

  /** One value, at most the MTU long (the Rust side cuts the pieces). */
  @Suppress("DEPRECATION")
  override fun write(data: ByteArray): Boolean {
    synchronized(writeLock) {
      val g = gatt ?: return false
      val c = writeChar ?: return false
      if (!ready || gone) return false
      // The stack may still be busy with the previous value for a moment and
      // refuses then. Only that is tried again: a value it took may have
      // reached the adapter even without an answer, and must not go twice.
      repeat(3) {
        writeOk = false
        var taken = false
        val done = await(2000) {
          taken = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            g.writeCharacteristic(c, data, writeType) == BluetoothStatusCodes.SUCCESS
          } else {
            c.writeType = writeType
            c.value = data
            g.writeCharacteristic(c)
          }
          taken
        }
        if (done) return writeOk
        if (taken || gone) return false
        Thread.sleep(20)
      }
      return false
    }
  }

  override fun close() {
    ready = false
    try { gatt?.disconnect() } catch (_: Exception) {}
    try { gatt?.close() } catch (_: Exception) {}
    gatt = null
    inbox.close()
  }

  companion object {
    val CCCD: UUID = UUID.fromString("00002902-0000-1000-8000-00805f9b34fb")

    // Insufficient authentication, insufficient encryption, and Android's
    // own GATT_AUTH_FAIL (0x89).
    val NOT_PAIRED = listOf(
      BluetoothGatt.GATT_INSUFFICIENT_AUTHENTICATION,
      BluetoothGatt.GATT_INSUFFICIENT_ENCRYPTION,
      0x89,
    )
  }
}

/** A USB serial adapter through usb-serial-for-android. */
private class UsbLink(private val port: UsbSerialPort) : Link(), SerialInputOutputManager.Listener {
  private val io = SerialInputOutputManager(port, this)

  init {
    io.start()
  }

  override fun onNewData(data: ByteArray) {
    inbox.put(data, data.size)
  }

  override fun onRunError(e: Exception) {
    inbox.close()
  }

  override fun write(data: ByteArray): Boolean =
    try {
      port.write(data, 500)
      true
    } catch (_: Exception) {
      false
    }

  fun setLine(baud: Int, even: Boolean): Boolean =
    try {
      val parity = if (even) UsbSerialPort.PARITY_EVEN else UsbSerialPort.PARITY_NONE
      port.setParameters(baud, 8, UsbSerialPort.STOPBITS_1, parity)
      true
    } catch (_: Exception) {
      false
    }

  fun setBreak(on: Boolean): Boolean =
    try {
      port.setBreak(on)
      true
    } catch (_: Exception) {
      // Gone, or a chip whose driver has no break.
      false
    }

  /**
   * Switches the break line at fixed times. The 5-baud wake-up address of
   * the K-line allows 10 ms per bit, and a call from the Rust side waits for
   * the main thread each time, so the whole pattern runs here. What came in
   * meanwhile is the echo of the breaks and is dropped.
   */
  fun clockBreaks(at: LongArray, low: BooleanArray, total: Long): JSObject {
    val began = JSArray()
    val done = JSArray()
    var ok = at.size == low.size
    val thread = Process.myTid()
    val priority = Process.getThreadPriority(thread)
    Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO)
    val start = System.nanoTime()
    val since = { (System.nanoTime() - start) / 1000 }
    try {
      for (i in at.indices) {
        if (!ok) break
        waitUntil(start + at[i] * 1000)
        began.put(since())
        ok = setBreak(low[i])
        done.put(since())
      }
      if (ok) waitUntil(start + total * 1000) else setBreak(false)
    } finally {
      Process.setThreadPriority(priority)
    }
    val end = since()
    val result = JSObject()
    result.put("echo", inbox.clear())
    result.put("began", began)
    result.put("done", done)
    result.put("end", end)
    result.put("ok", ok)
    result.put("sinceEnd", since() - end)
    return result
  }

  /** Sleeps most of the way and spins the rest: a sleep ends late. */
  private fun waitUntil(nanos: Long) {
    while (true) {
      val left = nanos - System.nanoTime()
      if (left <= 0) return
      if (left > 3_000_000) LockSupport.parkNanos(left - 2_000_000) else Thread.yield()
    }
  }

  override fun close() {
    try { io.stop() } catch (_: Exception) {}
    try { port.close() } catch (_: Exception) {}
    inbox.close()
  }
}

/** The speech output of the phone, bound while the driving mode is open. */
private class Speech(context: Context) {
  private val audio = context.getSystemService(Context.AUDIO_SERVICE) as? AudioManager
  private val sound = AudioAttributes.Builder()
    .setUsage(AudioAttributes.USAGE_ASSISTANCE_NAVIGATION_GUIDANCE)
    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
    .build()
  // Music gets quieter while something is said, like with a navigation app.
  private val focus = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
    AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK).setAudioAttributes(sound).build()
  } else {
    null
  }
  private val waiting = AtomicInteger(0)
  private val answered = CountDownLatch(1)
  @Volatile private var works = false
  private val engine = TextToSpeech(context) { status ->
    works = status == TextToSpeech.SUCCESS
    answered.countDown()
  }
  private var language = ""
  private var hasVoice = false

  @Synchronized
  fun speak(code: String, text: String): Boolean {
    // The answer comes on the main thread; this runs in the pool.
    if (!answered.await(5, TimeUnit.SECONDS) || !works) return false
    if (code != language) {
      language = code
      hasVoice = chooseVoice(Locale.forLanguageTag(code))
      engine.setAudioAttributes(sound)
      engine.setOnUtteranceProgressListener(progress)
    }
    if (!hasVoice) return false
    if (text.isEmpty()) return true
    if (waiting.getAndIncrement() == 0) duck(true)
    val taken = engine.speak(text, TextToSpeech.QUEUE_ADD, null, "warning") == TextToSpeech.SUCCESS
    if (!taken) said()
    return taken
  }

  /** Only voices that are installed and need no network; the region of the phone comes first. */
  private fun chooseVoice(wanted: Locale): Boolean {
    val name = threeLetters(wanted)
    val home = Locale.getDefault().country
    val voice = try {
      engine.voices.orEmpty()
        .filter { threeLetters(it.locale) == name && !it.isNetworkConnectionRequired }
        .filter { it.features?.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED) != true }
        .maxWithOrNull(compareBy<Voice>({ it.locale.country == home }, { it.quality }))
    } catch (_: Exception) {
      null // some speech outputs fail to list their voices
    }
    return voice != null && engine.setVoice(voice) == TextToSpeech.SUCCESS
  }

  /** Some speech outputs name their languages with two letters, others with three. */
  private fun threeLetters(locale: Locale): String =
    try { locale.isO3Language } catch (_: Exception) { locale.language }

  private val progress = object : UtteranceProgressListener() {
    override fun onStart(id: String?) {}
    override fun onDone(id: String?) = said()
    @Deprecated("Deprecated in Java")
    override fun onError(id: String?) = said()
  }

  private fun said() {
    if (waiting.decrementAndGet() == 0) duck(false)
  }

  private fun duck(on: Boolean) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O || focus == null) return
    if (on) audio?.requestAudioFocus(focus) else audio?.abandonAudioFocusRequest(focus)
  }

  fun close() {
    engine.stop()
    engine.shutdown()
    duck(false)
  }
}

@TauriPlugin(
  permissions = [
    Permission(
      strings = [Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_CONNECT],
      alias = "bluetooth"
    ),
    // Up to Android 11 a Bluetooth LE scan finds nothing without it.
    Permission(
      strings = [Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION],
      alias = "location"
    ),
    // Android 13+: ongoing notification for the background collection service.
    Permission(
      strings = [Manifest.permission.POST_NOTIFICATIONS],
      alias = "notifications"
    )
  ]
)
class AdapterPlugin(private val activity: Activity) : Plugin(activity) {
  private val links = ConcurrentHashMap<Int, Link>()
  private val REQ_NOTIFICATIONS = 4801
  private val nextId = AtomicInteger(1)
  // Opening and reading block; the commands arrive on the main thread.
  private val pool = Executors.newCachedThreadPool()

  private fun base64(bytes: ByteArray): String = Base64.encodeToString(bytes, Base64.NO_WRAP)

  private fun background(invoke: Invoke, work: () -> Unit) {
    pool.execute {
      try {
        work()
      } catch (e: Exception) {
        invoke.reject(e.message ?: e.toString())
      }
    }
  }

  private fun remember(link: Link): Int {
    val id = nextId.getAndIncrement()
    links[id] = link
    return id
  }

  // --- Bluetooth ----------------------------------------------------------------------------

  /** Android 12 and newer ask at run time; older versions grant Bluetooth with the app. */
  private fun bluetoothGranted(): Boolean =
    Build.VERSION.SDK_INT < Build.VERSION_CODES.S ||
      getPermissionState("bluetooth") == PermissionState.GRANTED

  /** Android 12 and newer scan for Bluetooth LE with "nearby devices"; older ones need the location. */
  private fun locationNeeded(): Boolean =
    Build.VERSION.SDK_INT < Build.VERSION_CODES.S &&
      getPermissionState("location") != PermissionState.GRANTED

  private fun locationOn(): Boolean {
    val manager = activity.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return false
    return LocationManagerCompat.isLocationEnabled(manager)
  }

  private fun bluetoothState(): JSObject {
    val adapter = (activity.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter
    val result = JSObject()
    result.put("available", adapter != null)
    result.put("needsPermission", Build.VERSION.SDK_INT >= Build.VERSION_CODES.S)
    result.put("granted", bluetoothGranted())
    val enabled = try { adapter?.isEnabled == true } catch (_: SecurityException) { false }
    result.put("enabled", enabled)
    result.put("locationNeeded", locationNeeded())
    result.put("settingsOnly", settingsOnly())
    return result
  }

  /**
   * Refused for good: Android answers the next request itself, without
   * showing its question. Only the settings of the app help then. (Closing
   * the question without an answer looks the same; the next request shows it
   * again.)
   */
  private fun settingsOnly(): Boolean {
    val missing = if (!bluetoothGranted()) "bluetooth" else if (locationNeeded()) "location" else return false
    return getPermissionState(missing) == PermissionState.DENIED
  }

  /** The page of this app in the Android settings, with its permissions. */
  @Command
  fun openAppSettings(invoke: Invoke) {
    val page = Uri.fromParts("package", activity.packageName, null)
    activity.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, page))
    invoke.resolve()
  }

  /** Whether the user lets this app open the installer of Android. */
  @Command
  fun mayInstall(invoke: Invoke) {
    val result = JSObject()
    result.put("allowed", activity.packageManager.canRequestPackageInstalls())
    invoke.resolve(result)
  }

  /** The switch for that in the Android settings, or the page of the app where a phone has none. */
  @Command
  fun openInstallSettings(invoke: Invoke) {
    val app = Uri.fromParts("package", activity.packageName, null)
    try {
      activity.startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, app))
    } catch (_: Exception) {
      activity.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, app))
    }
    invoke.resolve()
  }

  /**
   * Opens the installer of Android with an APK that update.rs has checked. In a task of its own:
   * Android ends this app when the user says yes, and the installer has to survive that.
   */
  @Command
  fun openInstaller(invoke: Invoke) {
    try {
      val file = File(invoke.parseArgs(FileArgs::class.java).path)
      val address = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file)
      val intent = Intent(Intent.ACTION_VIEW)
      intent.setDataAndType(address, "application/vnd.android.package-archive")
      intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
      activity.startActivity(intent)
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject(e.message ?: e.javaClass.simpleName)
    }
  }

  /** Only the version, for a problem report: no name, model or number of the device. */
  @Command
  fun systemVersion(invoke: Invoke) {
    val result = JSObject()
    result.put("release", Build.VERSION.RELEASE)
    result.put("sdk", Build.VERSION.SDK_INT)
    invoke.resolve(result)
  }

  /** Which app installed this one, empty when Android does not say. */
  @Command
  fun installer(invoke: Invoke) {
    val manager = activity.packageManager
    val name = try {
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        manager.getInstallSourceInfo(activity.packageName).installingPackageName
      } else {
        @Suppress("DEPRECATION")
        manager.getInstallerPackageName(activity.packageName)
      }
    } catch (_: Exception) {
      null
    }
    val result = JSObject()
    result.put("name", name ?: "")
    invoke.resolve(result)
  }

  @Command
  fun bluetoothStatus(invoke: Invoke) {
    invoke.resolve(bluetoothState())
  }

  @Command
  fun requestBluetooth(invoke: Invoke) {
    if (!bluetoothGranted()) {
      requestPermissionForAlias("bluetooth", invoke, "bluetoothPermissionDone")
    } else if (locationNeeded()) {
      requestPermissionForAlias("location", invoke, "bluetoothPermissionDone")
    } else {
      invoke.resolve(bluetoothState())
    }
  }

  @PermissionCallback
  fun bluetoothPermissionDone(invoke: Invoke) {
    invoke.resolve(bluetoothState())
  }

  /** The paired devices; adapters are paired once in the system settings (PIN 1234 or 0000). */
  @SuppressLint("MissingPermission")
  @Command
  fun pairedDevices(invoke: Invoke) {
    if (!bluetoothGranted()) {
      invoke.reject("permission")
      return
    }
    val adapter = (activity.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter
    val list = JSArray()
    try {
      for (device in adapter?.bondedDevices.orEmpty()) {
        // Classic or dual mode only: a pure LE device has no serial port.
        if (device.type == BluetoothDevice.DEVICE_TYPE_LE) continue
        val item = JSObject()
        item.put("address", device.address)
        item.put("name", device.name ?: "")
        list.put(item)
      }
    } catch (e: SecurityException) {
      invoke.reject("permission")
      return
    }
    val result = JSObject()
    result.put("devices", list)
    invoke.resolve(result)
  }

  /**
   * Runs [work] while [receive] gets the broadcasts of the given actions.
   * They come from the Bluetooth process, which is not the system itself, so
   * the receiver has to be an exported one; only the system may send them.
   */
  private fun <T> listening(actions: List<String>, receive: (Intent) -> Unit, work: () -> T): T {
    val receiver = object : BroadcastReceiver() {
      override fun onReceive(context: Context, intent: Intent) = receive(intent)
    }
    val filter = IntentFilter()
    for (action in actions) filter.addAction(action)
    ContextCompat.registerReceiver(activity, receiver, filter, ContextCompat.RECEIVER_EXPORTED)
    try {
      return work()
    } finally {
      activity.unregisterReceiver(receiver)
    }
  }

  private fun deviceOf(intent: Intent): BluetoothDevice? =
    IntentCompat.getParcelableExtra(intent, BluetoothDevice.EXTRA_DEVICE, BluetoothDevice::class.java)

  /**
   * Classic devices in range that are not paired yet. Asks who is there
   * (an inquiry) and sends nothing to any single device.
   */
  @SuppressLint("MissingPermission")
  @Command
  fun classicScan(invoke: Invoke) {
    val args = invoke.parseArgs(BleScanArgs::class.java)
    background(invoke) {
      val adapter = readyToScan()
      val seen = ConcurrentHashMap<String, JSObject>()
      val finished = CountDownLatch(1)
      val actions = listOf(
        BluetoothDevice.ACTION_FOUND,
        BluetoothDevice.ACTION_NAME_CHANGED,
        BluetoothAdapter.ACTION_DISCOVERY_FINISHED,
      )
      listening(actions, { intent ->
        val device = deviceOf(intent)
        if (device == null) {
          finished.countDown()
        } else if (device.type != BluetoothDevice.DEVICE_TYPE_LE && device.bondState == BluetoothDevice.BOND_NONE) {
          // The name often comes with a second broadcast, without a signal.
          val item = JSObject()
          val before = seen[device.address]
          item.put("address", device.address)
          item.put("name", (intent.getStringExtra(BluetoothDevice.EXTRA_NAME) ?: device.name ?: "").trim())
          item.put(
            "rssi",
            if (intent.hasExtra(BluetoothDevice.EXTRA_RSSI)) {
              intent.getShortExtra(BluetoothDevice.EXTRA_RSSI, 0).toInt()
            } else {
              before?.optInt("rssi") ?: 0
            },
          )
          seen[device.address] = item
        }
      }) {
        if (!adapter.startDiscovery()) throw IllegalStateException("scan-failed")
        finished.await(args.timeout.coerceIn(1000, 30000), TimeUnit.MILLISECONDS)
        adapter.cancelDiscovery()
      }
      val list = JSArray()
      for (item in seen.values) list.put(item)
      val result = JSObject()
      result.put("devices", list)
      invoke.resolve(result)
    }
  }

  /**
   * Pairs a classic adapter: Android shows its question for the PIN, and
   * this waits for the answer.
   */
  @SuppressLint("MissingPermission")
  private fun pair(device: BluetoothDevice) {
    val decided = CountDownLatch(1)
    listening(listOf(BluetoothDevice.ACTION_BOND_STATE_CHANGED), { intent ->
      val state = intent.getIntExtra(BluetoothDevice.EXTRA_BOND_STATE, BluetoothDevice.ERROR)
      if (deviceOf(intent)?.address == device.address && state != BluetoothDevice.BOND_BONDING) {
        decided.countDown()
      }
    }) {
      if (device.bondState == BluetoothDevice.BOND_BONDING || device.createBond()) {
        decided.await(60, TimeUnit.SECONDS)
      }
    }
    if (device.bondState != BluetoothDevice.BOND_BONDED) throw IllegalStateException("not-paired")
  }

  /** Torque or Torque free is installed. Android does not tell whether it runs. */
  private fun torqueInstalled(): Boolean {
    val packages = activity.packageManager
    for (name in listOf("org.prowl.torque", "org.prowl.torquefree")) {
      try {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
          packages.getPackageInfo(name, PackageManager.PackageInfoFlags.of(0))
        } else {
          @Suppress("DEPRECATION")
          packages.getPackageInfo(name, 0)
        }
        return true
      } catch (_: PackageManager.NameNotFoundException) {
        // Not installed, or hidden from this app.
      }
    }
    return false
  }

  @SuppressLint("MissingPermission")
  @Command
  fun openBluetooth(invoke: Invoke) {
    val args = invoke.parseArgs(BluetoothArgs::class.java)
    background(invoke) {
      if (!bluetoothGranted()) throw IllegalStateException("permission")
      val adapter = (activity.getSystemService(Context.BLUETOOTH_SERVICE) as BluetoothManager).adapter
        ?: throw IllegalStateException("no-bluetooth")
      // Switched off, every device looks as if it were not paired.
      if (!adapter.isEnabled) throw IllegalStateException("off")
      val device = adapter.getRemoteDevice(args.address)
      try { adapter.cancelDiscovery() } catch (_: SecurityException) {}
      if (device.bondState != BluetoothDevice.BOND_BONDED) pair(device)
      val spp = UUID.fromString("00001101-0000-1000-8000-00805F9B34FB")
      // Cheap clones often only answer on one of these three ways.
      val attempts: List<() -> BluetoothSocket> = listOf(
        { device.createRfcommSocketToServiceRecord(spp) },
        { device.createInsecureRfcommSocketToServiceRecord(spp) },
        {
          device.javaClass.getMethod("createRfcommSocket", Int::class.javaPrimitiveType)
            .invoke(device, 1) as BluetoothSocket
        },
      )
      var last: Exception? = null
      // The shortest of the three tries to connect. A refused connection
      // often comes back quickly, an adapter that is off or out of range
      // takes the whole page timeout; this is only a hint for the log.
      var shortest = Long.MAX_VALUE
      for (attempt in attempts) {
        var socket: BluetoothSocket? = null
        val started = SystemClock.elapsedRealtime()
        try {
          socket = attempt()
          socket.connect()
          val result = JSObject()
          result.put("id", remember(BluetoothLink(socket)))
          invoke.resolve(result)
          return@background
        } catch (e: Exception) {
          last = e
          shortest = minOf(shortest, SystemClock.elapsedRealtime() - started)
          try { socket?.close() } catch (_: Exception) {}
        }
      }
      // Every way failed. Classic adapters talk to one device only, so
      // another OBD app may hold this one; the words tell the Rust side.
      // The shortest time goes with it: the Rust side takes it as a refusal
      // only when an attempt failed quickly or Android said so, since an
      // adapter that is off or out of range fails every way as well.
      val torque = if (torqueInstalled()) " torque-installed" else ""
      throw IllegalStateException(
        "bt-connect-failed$torque after ${shortest}ms: ${last?.message ?: "connect"}",
        last,
      )
    }
  }

  // --- Bluetooth LE ---------------------------------------------------------------------------

  /** Everything a search needs is there, or the word for what is missing. */
  private fun readyToScan(): BluetoothAdapter {
    if (!bluetoothGranted()) throw IllegalStateException("permission")
    if (locationNeeded()) throw IllegalStateException("location-permission")
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S && !locationOn()) {
      throw IllegalStateException("location-off")
    }
    val adapter = (activity.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter
      ?: throw IllegalStateException("no-bluetooth")
    if (!adapter.isEnabled) throw IllegalStateException("off")
    return adapter
  }

  /**
   * Bluetooth LE devices in range, for the given time: address, name,
   * signal strength and the services they advertise. Only listens; nothing
   * is sent to any device.
   */
  @SuppressLint("MissingPermission")
  @Command
  fun bleScan(invoke: Invoke) {
    val args = invoke.parseArgs(BleScanArgs::class.java)
    background(invoke) {
      val scanner = readyToScan().bluetoothLeScanner ?: throw IllegalStateException("off")
      val seen = ConcurrentHashMap<String, ScanResult>()
      val failed = AtomicInteger(0)
      val stopped = CountDownLatch(1)
      val callback = object : ScanCallback() {
        override fun onScanResult(callbackType: Int, result: ScanResult) {
          seen[result.device.address] = result
        }

        override fun onBatchScanResults(results: MutableList<ScanResult>) {
          for (r in results) seen[r.device.address] = r
        }

        override fun onScanFailed(errorCode: Int) {
          failed.set(errorCode)
          stopped.countDown()
        }
      }
      val settings = ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build()
      scanner.startScan(null, settings, callback)
      stopped.await(args.timeout.coerceIn(1000, 30000), TimeUnit.MILLISECONDS)
      try { scanner.stopScan(callback) } catch (_: Exception) {}
      if (failed.get() != 0 && seen.isEmpty()) throw IllegalStateException("scan-failed ${failed.get()}")
      val list = JSArray()
      for (r in seen.values) {
        val name = r.scanRecord?.deviceName
          ?: try { r.device.name } catch (_: SecurityException) { null }
          ?: ""
        val uuids = JSArray()
        for (u in r.scanRecord?.serviceUuids.orEmpty()) uuids.put(u.uuid.toString())
        val item = JSObject()
        item.put("address", r.device.address)
        item.put("name", name.trim())
        item.put("rssi", r.rssi)
        item.put("services", uuids)
        list.put(item)
      }
      val result = JSObject()
      result.put("devices", list)
      invoke.resolve(result)
    }
  }

  /**
   * Connects and reads the services, without writing anything. The link is
   * kept under its number; the Rust side then either sets it up or closes it.
   */
  @SuppressLint("MissingPermission")
  @Command
  fun bleConnect(invoke: Invoke) {
    val args = invoke.parseArgs(BleConnectArgs::class.java)
    background(invoke) {
      if (!bluetoothGranted()) throw IllegalStateException("permission")
      val adapter = (activity.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter
        ?: throw IllegalStateException("no-bluetooth")
      if (!adapter.isEnabled) throw IllegalStateException("off")
      val device = adapter.getRemoteDevice(args.address)
      // The first attempt often ends at once in the stack's error 133; a
      // second one after a short pause usually works. A device that is
      // simply not there gets no second wait.
      var last: Exception? = null
      repeat(2) {
        val link = BleLink()
        val started = SystemClock.elapsedRealtime()
        try {
          link.connect(activity, device, args.timeout)
          val name = try { device.name ?: "" } catch (_: SecurityException) { "" }
          val result = JSObject()
          result.put("id", remember(link))
          result.put("name", name)
          result.put("services", link.services())
          invoke.resolve(result)
          return@background
        } catch (e: Exception) {
          last = e
          link.close()
          if (SystemClock.elapsedRealtime() - started >= args.timeout) throw e
          Thread.sleep(500)
        }
      }
      throw last ?: IllegalStateException("connect")
    }
  }

  /** Notifications on, a larger MTU, and from then on writes are allowed. */
  @Command
  fun bleSetup(invoke: Invoke) {
    val args = invoke.parseArgs(BleSetupArgs::class.java)
    val link = links[args.id] as? BleLink
    background(invoke) {
      if (link == null) throw IllegalStateException("connect")
      link.setup(args)
      val result = JSObject()
      result.put("mtu", link.mtu)
      invoke.resolve(result)
    }
  }

  // --- The screen ---------------------------------------------------------------------------

  // --- Background collection service --------------------------------------------------------

  @Volatile private var notificationAsked = false
  @Volatile private var collectionStarted = false

  /**
   * Starts or stops the connectedDevice foreground service. Starting is only
   * attempted while the app is in the foreground (Android 12+ restriction);
   * returns { started: Boolean }.
   */
  @Command
  fun backgroundService(invoke: Invoke) {
    val args = invoke.parseArgs(BackgroundServiceArgs::class.java)
    if (!args.active) {
      // As a command after the start, never stopService: ending a foreground
      // service before it called startForeground ends the app.
      if (collectionStarted) {
        collectionStarted = false
        try {
          activity.startService(
            Intent(activity, CollectionService::class.java).setAction(CollectionService.ACTION_STOP)
          )
        } catch (_: Exception) {
        }
      }
      val res = JSObject()
      res.put("started", false)
      invoke.resolve(res)
      return
    }

    val inForeground = ProcessLifecycleOwner.get().lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)
    if (!inForeground) {
      val res = JSObject()
      res.put("started", false)
      invoke.resolve(res)
      return
    }

    // Android 13+: request POST_NOTIFICATIONS once without blocking the worker.
    // The foreground service still runs if the user declines.
    if (
      Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
      !notificationAsked &&
      ContextCompat.checkSelfPermission(activity, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
    ) {
      notificationAsked = true
      activity.runOnUiThread {
        try {
          ActivityCompat.requestPermissions(
            activity,
            arrayOf(Manifest.permission.POST_NOTIFICATIONS),
            REQ_NOTIFICATIONS
          )
        } catch (_: Exception) {
        }
      }
    }

    val intent = Intent(activity, CollectionService::class.java).apply {
      action = CollectionService.ACTION_START
      putExtra(CollectionService.EXTRA_TITLE, args.title)
      putExtra(CollectionService.EXTRA_BODY, args.body)
      putExtra(CollectionService.EXTRA_CHANNEL_NAME, args.channelName)
    }
    val started = try {
      ContextCompat.startForegroundService(activity, intent)
      true
    } catch (_: Exception) {
      false
    }
    collectionStarted = started
    val res = JSObject()
    res.put("started", started)
    invoke.resolve(res)
  }

  /** Keeps the screen on while values are read; off again gives the phone its own timeout back. */
  @Command
  fun keepScreenOn(invoke: Invoke) {
    val args = invoke.parseArgs(ScreenArgs::class.java)
    activity.runOnUiThread {
      if (args.on) {
        activity.window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
      } else {
        activity.window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
      }
    }
    // The worker does not have to wait for the window.
    invoke.resolve()
  }

  /** The strips behind the system bars in the colour of the interface, with symbols one can read on it. */
  @Command
  fun systemBars(invoke: Invoke) {
    val args = invoke.parseArgs(BarsArgs::class.java)
    val color = try {
      Color.parseColor(args.color)
    } catch (e: IllegalArgumentException) {
      return invoke.reject(args.color)
    }
    activity.runOnUiThread {
      activity.findViewById<View>(android.R.id.content).setBackgroundColor(color)
      val bars = WindowCompat.getInsetsController(activity.window, activity.window.decorView)
      bars.isAppearanceLightStatusBars = args.light
      bars.isAppearanceLightNavigationBars = args.light
    }
    invoke.resolve()
  }

  // --- Speech -------------------------------------------------------------------------------

  private var speech: Speech? = null

  @Synchronized
  private fun speech(): Speech = speech ?: Speech(activity.applicationContext).also { speech = it }

  @Synchronized
  private fun endSpeech() {
    speech?.close()
    speech = null
  }

  /** Reads a text aloud; an empty one only binds the speech output and looks for a voice. */
  @Command
  fun speak(invoke: Invoke) {
    val args = invoke.parseArgs(SpeakArgs::class.java)
    background(invoke) {
      val result = JSObject()
      result.put("ok", speech().speak(args.language, args.text))
      invoke.resolve(result)
    }
  }

  @Command
  fun stopSpeaking(invoke: Invoke) {
    endSpeech()
    invoke.resolve()
  }

  // --- USB ----------------------------------------------------------------------------------

  private fun usbManager() = activity.getSystemService(Context.USB_SERVICE) as UsbManager

  /**
   * The OpenDIAG adapter (opendiag-firmware, usb_cdc.c). Its port 0 is the
   * ELM327 data link and port 1 the debug console, whose shell can drive the
   * adapter's pins. The same ids are in serial.rs.
   */
  private fun isOpenDiag(device: UsbDevice) =
    device.vendorId == 0x1209 && device.productId == 0xD1A6

  @Command
  fun usbDevices(invoke: Invoke) {
    val list = JSArray()
    for (driver in UsbSerialProber.getDefaultProber().findAllDrivers(usbManager())) {
      val device = driver.device
      val opendiag = isOpenDiag(device)
      // Without the data port there is nothing to offer, and no other port
      // of the adapter may stand in for it.
      if (opendiag && driver.ports.none { it.portNumber == 0 }) continue
      val item = JSObject()
      item.put("device", device.deviceName)
      item.put("vid", device.vendorId)
      item.put("pid", device.productId)
      item.put("product", device.productName ?: "")
      item.put("driver", driver.javaClass.simpleName.removeSuffix("SerialDriver"))
      if (opendiag) item.put("interface", 0)
      list.put(item)
    }
    val result = JSObject()
    result.put("devices", list)
    invoke.resolve(result)
  }

  /** Asks the user for access to one USB device and waits for the answer. */
  private fun usbPermission(manager: UsbManager, device: UsbDevice): Boolean {
    if (manager.hasPermission(device)) return true
    val action = activity.packageName + ".USB_PERMISSION"
    val answered = CountDownLatch(1)
    val receiver = object : BroadcastReceiver() {
      override fun onReceive(context: Context, intent: Intent) {
        answered.countDown()
      }
    }
    ContextCompat.registerReceiver(
      activity, receiver, IntentFilter(action), ContextCompat.RECEIVER_NOT_EXPORTED
    )
    try {
      val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
      val intent = PendingIntent.getBroadcast(
        activity, 0, Intent(action).setPackage(activity.packageName), flags
      )
      manager.requestPermission(device, intent)
      answered.await(60, TimeUnit.SECONDS)
    } finally {
      try { activity.unregisterReceiver(receiver) } catch (_: Exception) {}
    }
    return manager.hasPermission(device)
  }

  @Command
  fun openUsb(invoke: Invoke) {
    val args = invoke.parseArgs(UsbArgs::class.java)
    background(invoke) {
      val manager = usbManager()
      val drivers = UsbSerialProber.getDefaultProber().findAllDrivers(manager)
      // Android numbers a cable anew each time it is plugged in. The only one
      // there is the one that was meant.
      val driver = drivers.firstOrNull { it.device.deviceName == args.device }
        ?: drivers.singleOrNull()
        ?: throw IllegalStateException("not found")
      if (!usbPermission(manager, driver.device)) throw IllegalStateException("permission")
      val connection = manager.openDevice(driver.device) ?: throw IllegalStateException("open")
      val port = if (isOpenDiag(driver.device)) {
        driver.ports.firstOrNull { it.portNumber == 0 }
          ?: throw IllegalStateException("no data port")
      } else {
        driver.ports.first()
      }
      try {
        port.open(connection)
        port.setParameters(args.baud, 8, UsbSerialPort.STOPBITS_1, UsbSerialPort.PARITY_NONE)
      } catch (e: Exception) {
        // Left open, the cable would stay busy for the next try.
        try { port.close() } catch (_: Exception) {}
        connection.close()
        throw e
      }
      try {
        port.dtr = true
        port.rts = true
      } catch (_: Exception) {
        // Not every chip has the lines.
      }
      if (args.kline) {
        // An FTDI chip collects bytes for 16 ms otherwise, and KWP1281
        // answers every single one.
        try { (port as? FtdiSerialDriver.FtdiSerialPort)?.setLatencyTimer(1) } catch (_: Exception) {}
      }
      val result = JSObject()
      result.put("id", remember(UsbLink(port)))
      invoke.resolve(result)
    }
  }

  private fun usbLink(id: Int): UsbLink? = links[id] as? UsbLink

  @Command
  fun usbLine(invoke: Invoke) {
    val args = invoke.parseArgs(UsbLineArgs::class.java)
    background(invoke) {
      val result = JSObject()
      result.put("ok", usbLink(args.id)?.setLine(args.baud, args.even) ?: false)
      invoke.resolve(result)
    }
  }

  @Command
  fun usbBreak(invoke: Invoke) {
    val args = invoke.parseArgs(UsbBreakArgs::class.java)
    background(invoke) {
      val result = JSObject()
      result.put("ok", usbLink(args.id)?.setBreak(args.on) ?: false)
      invoke.resolve(result)
    }
  }

  @Command
  fun usbClock(invoke: Invoke) {
    val args = invoke.parseArgs(UsbClockArgs::class.java)
    background(invoke) {
      val link = usbLink(args.id) ?: throw IllegalStateException("not found")
      invoke.resolve(link.clockBreaks(args.at, args.low, args.total))
    }
  }

  // --- An open link -------------------------------------------------------------------------

  @Command
  fun write(invoke: Invoke) {
    val args = invoke.parseArgs(WriteArgs::class.java)
    val link = links[args.id]
    background(invoke) {
      val ok = link?.write(Base64.decode(args.data, Base64.DEFAULT)) ?: false
      val result = JSObject()
      result.put("ok", ok)
      invoke.resolve(result)
    }
  }

  @Command
  fun read(invoke: Invoke) {
    val args = invoke.parseArgs(ReadArgs::class.java)
    val link = links[args.id]
    background(invoke) {
      val bytes = link?.inbox?.take(args.timeout) ?: ByteArray(0)
      val result = JSObject()
      result.put("data", base64(bytes))
      result.put("closed", link == null || link.inbox.closed)
      invoke.resolve(result)
    }
  }

  @Command
  fun flush(invoke: Invoke) {
    val args = invoke.parseArgs(LinkArgs::class.java)
    links[args.id]?.inbox?.clear()
    invoke.resolve()
  }

  @Command
  fun close(invoke: Invoke) {
    val args = invoke.parseArgs(LinkArgs::class.java)
    val link = links.remove(args.id)
    background(invoke) {
      link?.close()
      invoke.resolve()
    }
  }

  // --- WLAN adapters ------------------------------------------------------------------------

  /**
   * A WLAN adapter has no internet, so Android keeps the mobile data as
   * the default way out and a socket to 192.168.0.10 would go there. While
   * connected, the app's sockets use the WLAN.
   */
  @Command
  fun bindWifi(invoke: Invoke) {
    val args = invoke.parseArgs(WifiArgs::class.java)
    val manager = activity.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
    var bound = false
    try {
      if (args.on) {
        @Suppress("DEPRECATION")
        val wifi = manager.allNetworks.firstOrNull {
          manager.getNetworkCapabilities(it)?.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) == true
        }
        if (wifi != null) bound = manager.bindProcessToNetwork(wifi)
      } else {
        manager.bindProcessToNetwork(null)
      }
    } catch (_: Exception) {
      bound = false
    }
    val result = JSObject()
    result.put("bound", bound)
    invoke.resolve(result)
  }

  // --- Files of the system dialog ---------------------------------------------------------

  @Command
  fun writeUri(invoke: Invoke) {
    val args = invoke.parseArgs(UriArgs::class.java)
    background(invoke) {
      activity.contentResolver.openOutputStream(Uri.parse(args.uri), "wt").use { out ->
        out ?: throw IllegalStateException("open")
        out.write(Base64.decode(args.data, Base64.DEFAULT))
      }
      invoke.resolve()
    }
  }

  @Command
  fun readUri(invoke: Invoke) {
    val args = invoke.parseArgs(UriArgs::class.java)
    background(invoke) {
      val uri = Uri.parse(args.uri)
      val bytes = activity.contentResolver.openInputStream(uri).use { input ->
        input?.readBytes() ?: throw IllegalStateException("open")
      }
      var name = ""
      activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
        if (it.moveToFirst()) name = it.getString(0) ?: ""
      }
      val result = JSObject()
      result.put("name", name)
      result.put("data", base64(bytes))
      invoke.resolve(result)
    }
  }

  override fun onDestroy(activity: AppCompatActivity) {
    for (link in links.values) link.close()
    links.clear()
    endSpeech()
    super.onDestroy(activity)
  }
}
