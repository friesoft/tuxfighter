plugins {
    id("com.android.application")
}

android {
    namespace = "org.friesoft.tuxfighter"
    compileSdk = 37

    defaultConfig {
        applicationId = "org.friesoft.tuxfighter"
        minSdk = 26
        targetSdk = 36

        // Parse semantic version for strictly monotonic versionCode calculation
        // Formula: major * 100_000_000 + minor * 1_000_000 + patch * 10_000 + commit_count
        val versionStr = (project.findProperty("version") ?: "0.1.0").toString()
        val versionParts = versionStr.split(".")
        val major = versionParts.getOrNull(0)?.toIntOrNull() ?: 0
        val minor = versionParts.getOrNull(1)?.toIntOrNull() ?: 1
        val patch = versionParts.getOrNull(2)?.split("-")?.get(0)?.toIntOrNull() ?: 0

        val envVersionCode = System.getenv("VERSION_CODE")?.toIntOrNull() ?: 1
        val isRelease = System.getenv("GITHUB_REF")?.startsWith("refs/tags/v") == true ||
            System.getenv("IS_RELEASE_BUILD") == "true"

        versionCode = (major * 100_000_000) + (minor * 1_000_000) + (patch * 10_000) + envVersionCode

        var resolvedVersionName = versionStr
        if (!isRelease) {
            val gitCommit = runCatching {
                providers.exec {
                    commandLine("git", "rev-parse", "--short", "HEAD")
                }.standardOutput.asText.get().trim()
            }.getOrDefault("")
            if (gitCommit.isNotEmpty()) {
                resolvedVersionName = "$resolvedVersionName-$gitCommit"
            }
        }
        versionName = resolvedVersionName

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    signingConfigs {
        create("release") {
            val storePath = System.getenv("SIGNING_KEY_STORE_PATH")
            if (!storePath.isNullOrEmpty() && file(storePath).exists()) {
                storeFile = file(storePath)
                storePassword = System.getenv("SIGNING_STORE_PASSWORD")
                keyAlias = System.getenv("SIGNING_KEY_ALIAS")
                keyPassword = System.getenv("SIGNING_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            val releaseSigning = signingConfigs.getByName("release")
            signingConfig = if (releaseSigning.storeFile != null) {
                releaseSigning
            } else {
                signingConfigs.getByName("debug")
            }
        }
    }

    sourceSets {
        getByName("main") {
            assets.srcDirs("../../../assets")
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
    }
}

java {
    toolchain {
        languageVersion = JavaLanguageVersion.of(25)
    }
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.8.0")
    implementation("androidx.core:core-ktx:1.20.0")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.11.1")
    implementation("androidx.games:games-activity:3.0.5")
    implementation("androidx.window:window:1.5.1")
    implementation("com.google.android.gms:play-services-games-v2:22.1.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
}
