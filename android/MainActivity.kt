package dev.dioxus.main

import android.content.res.Configuration
import android.os.Bundle
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.core.view.WindowCompat
import app.voyage.zachatrocity.BuildConfig

typealias BuildConfig = BuildConfig

class MainActivity : WryActivity() {
    override val handleBackNavigation: Boolean = false

    private var appWebView: WebView? = null

    private val backCallback = object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {
            val webView = appWebView
            if (webView == null) {
                performSystemBack()
                return
            }

            webView.evaluateJavascript(
                "(function() { return typeof window.__voyageHandleBack === 'function' && window.__voyageHandleBack() === true; })()"
            ) { result ->
                if (!isFinishing && !isDestroyed && result != "true") {
                    performSystemBack()
                }
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        applyInitialSystemBars(resources.configuration.uiMode)
        onBackPressedDispatcher.addCallback(this, backCallback)
    }

    override fun onResume() {
        super.onResume()
        backCallback.isEnabled = true
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        appWebView = webView
    }

    override fun onDestroy() {
        appWebView = null
        super.onDestroy()
    }

    private fun performSystemBack() {
        backCallback.isEnabled = false
        try {
            onBackPressedDispatcher.onBackPressed()
        } finally {
            if (!isFinishing && !isDestroyed) {
                backCallback.isEnabled = true
            }
        }
    }

    private fun applyInitialSystemBars(uiMode: Int) {
        val isNight =
            (uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
        val barColor = if (isNight) 0xFF162333.toInt() else 0xFFFFFFFF.toInt()
        val canvasColor = if (isNight) 0xFF0D1620.toInt() else 0xFFF5EFE6.toInt()

        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS)
        @Suppress("DEPRECATION")
        window.clearFlags(WindowManager.LayoutParams.FLAG_TRANSLUCENT_STATUS)
        @Suppress("DEPRECATION")
        window.clearFlags(WindowManager.LayoutParams.FLAG_TRANSLUCENT_NAVIGATION)

        @Suppress("DEPRECATION")
        window.statusBarColor = barColor
        @Suppress("DEPRECATION")
        window.navigationBarColor = barColor
        window.decorView.setBackgroundColor(canvasColor)

        val insetsController = WindowCompat.getInsetsController(window, window.decorView)
        insetsController.isAppearanceLightStatusBars = !isNight
        insetsController.isAppearanceLightNavigationBars = !isNight
    }
}
