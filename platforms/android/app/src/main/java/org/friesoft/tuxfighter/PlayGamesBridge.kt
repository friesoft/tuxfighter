package org.friesoft.tuxfighter

import android.app.Activity
import android.util.Log
import com.google.android.gms.games.PlayGames
import com.google.android.gms.games.PlayGamesSdk

/**
 * Lightweight Google Play Games Services v2 bridge.
 *
 * Stays safely dormant whenever `R.bool.gpgs_enabled` is false (default until Play Console
 * credentials and achievement IDs are filled in `res/values/games-ids.xml`) or when Play
 * Services is unavailable on sideloaded / de-Googled Android devices.
 */
class PlayGamesBridge(private val activity: Activity) {
    companion object {
        private const val TAG = "TuxFighterGPGS"
        private const val RC_ACHIEVEMENTS_UI = 9003
        private const val PLACEHOLDER_ID = "REPLACE_WITH_PLAY_CONSOLE_ID"
    }

    @Volatile
    private var enabled: Boolean = false

    @Volatile
    private var signedIn: Boolean = false

    fun initialize() {
        enabled = runCatching { activity.resources.getBoolean(R.bool.gpgs_enabled) }
            .getOrDefault(false)
        if (!enabled) {
            return
        }

        runCatching {
            PlayGamesSdk.initialize(activity)
            val signInClient = PlayGames.getGamesSignInClient(activity)
            signInClient.isAuthenticated.addOnCompleteListener { task ->
                val isAuth = task.isSuccessful && (task.result?.isAuthenticated == true)
                signedIn = isAuth
                Log.i(TAG, "Play Games Services v2 silent auth: $isAuth")
            }
        }.onFailure { err ->
            Log.w(TAG, "Play Games Services init skipped: ${err.message}")
            enabled = false
        }
    }

    fun isAvailable(): Boolean = enabled

    fun unlockAchievement(key: String) {
        if (!enabled) return
        val achievementId = resolveAchievementId(key) ?: return
        activity.runOnUiThread {
            runCatching {
                PlayGames.getAchievementsClient(activity).unlock(achievementId)
            }.onFailure { err ->
                Log.w(TAG, "Failed to unlock GPGS achievement '$key': ${err.message}")
            }
        }
    }

    fun incrementAchievement(key: String, delta: Int) {
        if (!enabled || delta <= 0) return
        val achievementId = resolveAchievementId(key) ?: return
        activity.runOnUiThread {
            runCatching {
                PlayGames.getAchievementsClient(activity).increment(achievementId, delta)
            }.onFailure { err ->
                Log.w(TAG, "Failed to increment GPGS achievement '$key': ${err.message}")
            }
        }
    }

    fun showAchievementsUi() {
        if (!enabled) return
        activity.runOnUiThread {
            runCatching {
                PlayGames.getAchievementsClient(activity)
                    .achievementsIntent
                    .addOnSuccessListener { intent ->
                        @Suppress("DEPRECATION")
                        activity.startActivityForResult(intent, RC_ACHIEVEMENTS_UI)
                    }
                    .addOnFailureListener { err ->
                        Log.w(TAG, "Unable to open GPGS achievements UI: ${err.message}")
                    }
            }.onFailure { err ->
                Log.w(TAG, "GPGS UI invocation error: ${err.message}")
            }
        }
    }

    private fun resolveAchievementId(key: String): String? {
        val resName = "achievement_$key"
        val resId = activity.resources.getIdentifier(resName, "string", activity.packageName)
        if (resId == 0) return null
        val id = runCatching { activity.getString(resId) }.getOrNull()?.trim() ?: return null
        if (id.isEmpty() || id == PLACEHOLDER_ID) return null
        return id
    }
}
