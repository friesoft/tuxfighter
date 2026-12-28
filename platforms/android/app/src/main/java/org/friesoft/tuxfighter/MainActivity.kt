package org.friesoft.tuxfighter

import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.BackEventCompat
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

    private var lastPostureCode = 0
    private var lastHasHinge = false
    private var lastHingeX0 = 0f
    private var lastHingeY0 = 0f
    private var lastHingeX1 = 0f
    private var lastHingeY1 = 0f
    private var lastInsetTop = 0f
    private var lastInsetBottom = 0f
    private var lastInsetLeft = 0f
    private var lastInsetRight = 0f

    // Starts disabled on root Title screen so Android plays native Predictive Back-to-Home animation.
    // Rust toggles this live via onRustSetBackHandledInApp() whenever entering gameplay or opening a modal.
    private val backCallback = object : OnBackPressedCallback(false) {
        override fun handleOnBackStarted(backEvent: BackEventCompat) {
            nativeUpdateBackGestureProgress(backEvent.progress, backEvent.swipeEdge)
        }

        override fun handleOnBackProgressed(backEvent: BackEventCompat) {
            nativeUpdateBackGestureProgress(backEvent.progress, backEvent.swipeEdge)
        }

        override fun handleOnBackCancelled() {
            nativeUpdateBackGestureProgress(0f, 0)
        }

        override fun handleOnBackPressed() {
            nativeUpdateBackGestureProgress(0f, 0)
            if (!nativeOnBackPressed()) {
                isEnabled = false
                onBackPressedDispatcher.onBackPressed()
            }
        }
    }

    private var activeNameDialog: androidx.appcompat.app.AlertDialog? = null

    private external fun nativeRegisterActivityBridge(localeLanguage: String, saveDir: String)

    private external fun nativeOnBackPressed(): Boolean

    private external fun nativeUpdateBackGestureProgress(progress: Float, swipeEdge: Int)

    private external fun nativeOnPlayerNameResult(submitted: Boolean, name: String)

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

    private fun pushLayoutToRust() {
        nativeUpdateFoldableLayout(
            lastPostureCode,
            lastHasHinge,
            lastHingeX0,
            lastHingeY0,
            lastHingeX1,
            lastHingeY1,
            lastInsetTop,
            lastInsetBottom,
            lastInsetLeft,
            lastInsetRight,
        )
    }

    @Suppress("unused")
    fun onRustSetBackHandledInApp(handled: Boolean) {
        runOnUiThread {
            backCallback.isEnabled = handled
        }
    }

    @Suppress("unused")
    fun onRustOpenPlayerNamePrompt(currentName: String, maxLen: Int, isDe: Boolean) {
        runOnUiThread {
            if (activeNameDialog?.isShowing == true) {
                return@runOnUiThread
            }
            val limit = maxLen.coerceAtLeast(1)
            val density = resources.displayMetrics.density
            fun dp(v: Float): Int = (v * density).toInt()

            val builder = androidx.appcompat.app.AlertDialog.Builder(
                this,
                androidx.appcompat.R.style.Theme_AppCompat_Dialog_Alert,
            )
            val dialogContext = builder.context
            val editText = androidx.appcompat.widget.AppCompatEditText(dialogContext).apply {
                setSingleLine(true)
                filters = arrayOf(android.text.InputFilter.LengthFilter(limit))
                imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_DONE
                inputType = android.text.InputType.TYPE_CLASS_TEXT or
                    android.text.InputType.TYPE_TEXT_FLAG_CAP_WORDS or
                    android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
                hint = if (isDe) "Name (optional)" else "Name (optional)"
                setTextColor(Color.WHITE)
                setHintTextColor(0xFF94A3B8.toInt())
                textSize = 16f
                background = android.graphics.drawable.GradientDrawable().apply {
                    setColor(0xFF0F172A.toInt())
                    setStroke(dp(1.5f).coerceAtLeast(1), 0xFF38BDF8.toInt())
                    cornerRadius = dp(10f).toFloat()
                }
                setPadding(dp(14f), dp(12f), dp(14f), dp(12f))
                isFocusable = true
                isFocusableInTouchMode = true
                isCursorVisible = true
                setText(currentName.take(limit))
                setSelection(text?.length ?: 0)
            }
            val padH = dp(20f)
            val padV = dp(12f)
            val container = android.widget.FrameLayout(dialogContext).apply {
                setPadding(padH, padV, padH, dp(4f))
                addView(
                    editText,
                    android.widget.FrameLayout.LayoutParams(
                        android.widget.FrameLayout.LayoutParams.MATCH_PARENT,
                        android.widget.FrameLayout.LayoutParams.WRAP_CONTENT,
                    ),
                )
            }
            var delivered = false
            fun finish(submitted: Boolean) {
                if (delivered) {
                    return
                }
                delivered = true
                val value = if (submitted) editText.text?.toString().orEmpty() else ""
                nativeOnPlayerNameResult(submitted, value)
            }

            val dialog = builder
                .setTitle(if (isDe) "Spielername" else "Player Name")
                .setMessage(
                    if (isDe) {
                        "Optionaler Name für die Rangliste"
                    } else {
                        "Optional name shown in Ranking"
                    }
                )
                .setView(container)
                .setPositiveButton(if (isDe) "Speichern" else "Save") { _, _ ->
                    finish(true)
                }
                .setNegativeButton(if (isDe) "Abbrechen" else "Cancel") { _, _ ->
                    finish(false)
                }
                .setOnCancelListener {
                    finish(false)
                }
                .setOnDismissListener {
                    activeNameDialog = null
                    finish(false)
                }
                .create()

            editText.setOnEditorActionListener { _, actionId, event ->
                val isDone = actionId == android.view.inputmethod.EditorInfo.IME_ACTION_DONE ||
                    actionId == android.view.inputmethod.EditorInfo.IME_ACTION_GO ||
                    actionId == android.view.inputmethod.EditorInfo.IME_NULL
                val isEnter = event?.keyCode == android.view.KeyEvent.KEYCODE_ENTER &&
                    event.action == android.view.KeyEvent.ACTION_UP
                if (isDone || isEnter) {
                    finish(true)
                    dialog.dismiss()
                    true
                } else {
                    false
                }
            }

            dialog.setOnShowListener {
                dialog.window?.let { win ->
                    win.clearFlags(
                        WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                            WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM,
                    )
                    win.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE)
                }
                editText.post {
                    editText.requestFocus()
                    val imm = getSystemService(android.content.Context.INPUT_METHOD_SERVICE)
                        as? android.view.inputmethod.InputMethodManager
                    imm?.showSoftInput(editText, android.view.inputmethod.InputMethodManager.SHOW_IMPLICIT)
                    dialog.window?.let { win ->
                        WindowInsetsControllerCompat(win, editText).show(WindowInsetsCompat.Type.ime())
                    }
                }
            }

            dialog.window?.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE)
            activeNameDialog = dialog
            dialog.show()
        }
    }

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

        onBackPressedDispatcher.addCallback(this, backCallback)

        playGames = PlayGamesBridge(this)
        playGames.initialize()

        // True edge-to-edge transparent system bars with BEHAVIOR_DEFAULT so the very FIRST swipe
        // triggers Back (and enables native Predictive Back animations!) instead of showing hidden bars.
        WindowCompat.setDecorFitsSystemWindows(window, false)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }
        if (Build.VERSION.SDK_INT < 35) {
            @Suppress("DEPRECATION")
            window.statusBarColor = Color.TRANSPARENT
            @Suppress("DEPRECATION")
            window.navigationBarColor = Color.TRANSPARENT
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
        }

        // Request highest supported display refresh rate (90 / 120 / 144 Hz) when available.
        requestHighRefreshRate()

        val controller = WindowInsetsControllerCompat(window, window.decorView)
        controller.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_DEFAULT
        controller.isAppearanceLightStatusBars = false
        controller.isAppearanceLightNavigationBars = false

        ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { _, insets ->
            val types = WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.systemBars()
            val visible = insets.getInsets(types)
            val stable = insets.getInsetsIgnoringVisibility(types)
            val density = resources.displayMetrics.density.coerceAtLeast(1f)
            lastInsetTop = maxOf(visible.top, stable.top) / density
            lastInsetBottom = maxOf(visible.bottom, stable.bottom) / density
            lastInsetLeft = maxOf(visible.left, stable.left) / density
            lastInsetRight = maxOf(visible.right, stable.right) / density
            pushLayoutToRust()
            insets
        }
        ViewCompat.requestApplyInsets(window.decorView)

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
                            lastPostureCode = when {
                                folding.state == FoldingFeature.State.HALF_OPENED &&
                                    folding.orientation == FoldingFeature.Orientation.HORIZONTAL -> 1
                                folding.state == FoldingFeature.State.HALF_OPENED &&
                                    folding.orientation == FoldingFeature.Orientation.VERTICAL -> 2
                                else -> 0
                            }
                            val b = folding.bounds
                            lastHasHinge = true
                            lastHingeX0 = b.left / w
                            lastHingeY0 = b.top / h
                            lastHingeX1 = b.right / w
                            lastHingeY1 = b.bottom / h
                        } else {
                            lastPostureCode = 0
                            lastHasHinge = false
                            lastHingeX0 = 0f
                            lastHingeY0 = 0f
                            lastHingeX1 = 0f
                            lastHingeY1 = 0f
                        }
                        pushLayoutToRust()
                    }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        ViewCompat.requestApplyInsets(window.decorView)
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
