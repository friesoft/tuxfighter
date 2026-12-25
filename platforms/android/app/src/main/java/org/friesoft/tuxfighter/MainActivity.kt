package org.friesoft.tuxfighter

import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import com.google.androidgamesdk.GameActivity
import kotlinx.coroutines.launch

class MainActivity : GameActivity() {
    companion object {
        init {
            System.loadLibrary("tuxfighter_android")
        }
    }

    private lateinit var playGames: PlayGamesBridge

    private var lastInsetTop = 0f
    private var lastInsetBottom = 0f
    private var lastInsetLeft = 0f
    private var lastInsetRight = 0f

    private external fun nativeRegisterActivityBridge(localeLanguage: String, saveDir: String)

    private external fun nativeOnBackPressed(): Boolean

    private external fun nativeUpdateFoldableLayout(
        postureCode: Int,
        hasHinge: Boolean,
        hingeX0: Float,
        hingeY0: Float,
        hingeX1: Float,
        hingeY1: Float,
        insetTop: Float,
        insetBottom: Float,
        insetLeft: Float,
        insetRight: Float,
    )

    @Suppress("unused")
    fun onRustIsPlayGamesAvailable(): Boolean = ::playGames.isInitialized && playGames.isAvailable()

    @Suppress("unused")
    fun onRustUnlockAchievement(key: String) {
        if (::playGames.isInitialized) {
            playGames.unlockAchievement(key)
        }
    }

    @Suppress("unused")
    fun onRustIncrementAchievement(key: String, delta: Int) {
        if (::playGames.isInitialized) {
            playGames.incrementAchievement(key, delta)
        }
    }

    @Suppress("unused")
    fun onRustShowAchievementsUi() {
        if (::playGames.isInitialized) {
            playGames.showAchievementsUi()
        }
    }

    @Suppress("unused")
    fun onRustTriggerHaptic(durationMs: Int, amplitude: Int) {
        runCatching {
            val ms = durationMs.coerceIn(5, 120).toLong()
            val amp = amplitude.coerceIn(1, 255)
            val vibrator = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                getSystemService(android.os.VibratorManager::class.java)?.defaultVibrator
            } else {
                @Suppress("DEPRECATION")
                getSystemService(android.content.Context.VIBRATOR_SERVICE) as? android.os.Vibrator
            }
            if (vibrator != null && vibrator.hasVibrator()) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    vibrator.vibrate(android.os.VibrationEffect.createOneShot(ms, amp))
                } else {
                    @Suppress("DEPRECATION")
                    vibrator.vibrate(ms)
                }
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Register locale & internal filesDir BEFORE GameActivity.onCreate() starts android_main
        // so Rust's initial profile load and language detection see the exact Android paths.
        nativeRegisterActivityBridge(
            java.util.Locale.getDefault().language,
            filesDir.absolutePath,
        )

        super.onCreate(savedInstanceState)

        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    if (!nativeOnBackPressed()) {
                        isEnabled = false
                        onBackPressedDispatcher.onBackPressed()
                        isEnabled = true
                    }
                }
            },
        )

        playGames = PlayGamesBridge(this)
        playGames.initialize()

        // Edge-to-edge immersive display while respecting display cutouts via safe insets.
        WindowCompat.setDecorFitsSystemWindows(window, false)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }

        // Request highest supported display refresh rate (90 / 120 / 144 Hz) when available.
        requestHighRefreshRate()

        val controller = WindowInsetsControllerCompat(window, window.decorView)
        controller.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        controller.hide(WindowInsetsCompat.Type.systemBars())

        ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { _, insets ->
            val safe = insets.getInsets(
                WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.systemBars()
            )
            val density = resources.displayMetrics.density.coerceAtLeast(1f)
            lastInsetTop = safe.top / density
            lastInsetBottom = safe.bottom / density
            lastInsetLeft = safe.left / density
            lastInsetRight = safe.right / density
            insets
        }

        // Observe Jetpack WindowManager for foldable posture (FLAT / TABLETOP / BOOK) & hinge rect.
        lifecycleScope.launch {
            lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) {
                WindowInfoTracker.getOrCreate(this@MainActivity)
                    .windowLayoutInfo(this@MainActivity)
                    .collect { info ->
                        val folding = info.displayFeatures
                            .filterIsInstance<FoldingFeature>()
                            .firstOrNull()

                        val metrics = resources.displayMetrics
                        val w = metrics.widthPixels.toFloat().coerceAtLeast(1f)
                        val h = metrics.heightPixels.toFloat().coerceAtLeast(1f)

                        if (folding != null) {
                            val postureCode = when {
                                folding.state == FoldingFeature.State.HALF_OPENED &&
                                    folding.orientation == FoldingFeature.Orientation.HORIZONTAL -> 1
                                folding.state == FoldingFeature.State.HALF_OPENED &&
                                    folding.orientation == FoldingFeature.Orientation.VERTICAL -> 2
                                else -> 0
                            }
                            val b = folding.bounds
                            nativeUpdateFoldableLayout(
                                postureCode,
                                true,
                                b.left / w,
                                b.top / h,
                                b.right / w,
                                b.bottom / h,
                                lastInsetTop,
                                lastInsetBottom,
                                lastInsetLeft,
                                lastInsetRight,
                            )
                        } else {
                            nativeUpdateFoldableLayout(
                                0,
                                false,
                                0f,
                                0f,
                                0f,
                                0f,
                                lastInsetTop,
                                lastInsetBottom,
                                lastInsetLeft,
                                lastInsetRight,
                            )
                        }
                    }
            }
        }
    }

    private fun requestHighRefreshRate() {
        val currentDisplay = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            display
        } else {
            @Suppress("DEPRECATION")
            windowManager.defaultDisplay
        } ?: return

        val bestMode = currentDisplay.supportedModes.maxByOrNull { it.refreshRate } ?: return
        val params = window.attributes
        params.preferredDisplayModeId = bestMode.modeId
        window.attributes = params
    }

    override fun onDestroy() {
        super.onDestroy()
        if (isFinishing) {
            // Bevy/winit/tracing hold process-global singletons on Android; ensure a clean
            // process restart if the user re-opens TuxFighter after exiting.
            android.os.Process.killProcess(android.os.Process.myPid())
        }
    }
}
