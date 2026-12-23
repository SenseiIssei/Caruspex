package dev.senseiissei.caruspex

import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.view.View
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    // The interface starts dark: light symbols in the system bars. In the light
    // look the page changes both (systemBars in AdapterPlugin.kt).
    enableEdgeToEdge(
      statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
      navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
    )
    // The back gesture on the first page: up to Android 11 it would end the
    // app, and the connection to the adapter with it. Newer versions put the
    // app into the background by themselves. Registered before Tauri's own
    // handling, so that one is asked first.
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
      onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {
          moveTaskToBack(true)
        }
      })
    }
    super.onCreate(savedInstanceState)
    // Android draws the app under the status bar, the navigation bar and
    // the keyboard; the page keeps out of their way, on the background of
    // the interface.
    val root = findViewById<View>(android.R.id.content)
    root.setBackgroundColor(Color.parseColor("#0a0c11"))
    ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
