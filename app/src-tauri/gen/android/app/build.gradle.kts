import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

// The version lives in one place only, the Cargo.toml of the workspace. The
// Tauri CLI would hand it over in tauri.properties, but only when
// tauri.conf.json repeats it.
val appVersion: String = providers.fileContents(
    rootProject.layout.projectDirectory.file("../../../../Cargo.toml")
).asText.get().let { cargo ->
    val section = cargo.substringAfter("[workspace.package]").substringBefore("\n[")
    Regex("""(?m)^version = "(\d+\.\d+\.\d+)"""").find(section)?.groupValues?.get(1)
        ?: error("No version under [workspace.package] in Cargo.toml")
}

// 0.29.0 becomes 29000, the numbering of the Tauri CLI. Android only installs
// an update whose number is not lower.
val appVersionCode: Int = appVersion.split(".").map(String::toInt)
    .let { (major, minor, patch) -> major * 1_000_000 + minor * 1_000 + patch }

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

android {
    // Platform 37.1: the SDK repository has no bare platform 37 (checked on
    // every channel). Same as OpenCarDev-Diag. `tauri android init` writes
    // compileSdk = 37 and would undo this line.
    compileSdk {
        version = release(37) { minorApiLevel = 1 }
    }
    namespace = "dev.senseiissei.caruspex"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "dev.senseiissei.caruspex"
        minSdk = 24
        targetSdk = 37
        versionCode = tauriProperties.getProperty("tauri.android.versionCode")?.toInt() ?: appVersionCode
        versionName = tauriProperties.getProperty("tauri.android.versionName") ?: appVersion
    }
    // The release key never lives in the repository: the CI writes the
    // keystore from a secret and passes the rest as variables (see
    // docs/android.md). Without them the release APK stays unsigned.
    val keystore = System.getenv("CARUSPEX_ANDROID_KEYSTORE_FILE")
    if (!keystore.isNullOrEmpty()) {
        signingConfigs {
            create("release") {
                storeFile = file(keystore)
                storePassword = System.getenv("CARUSPEX_ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("CARUSPEX_ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("CARUSPEX_ANDROID_KEY_PASSWORD")
            }
        }
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            if (!keystore.isNullOrEmpty()) {
                signingConfig = signingConfigs.getByName("release")
            }
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures {
        buildConfig = true
    }
    // The list of libraries that Android's build tool would add, encrypted for
    // Google Play, so nobody else can read it. The SBOM of the release has it
    // in the open, and F-Droid takes no APK with it.
    dependenciesInfo {
        includeInApk = false
        includeInBundle = false
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_17
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.18.0")
    implementation("androidx.appcompat:appcompat:1.8.0")
    implementation("androidx.activity:activity-ktx:1.13.0")
    implementation("com.google.android.material:material:1.14.0")
    implementation("androidx.lifecycle:lifecycle-process:2.11.1")
    // USB serial adapters on an OTG cable: FTDI, CH340, CP210x, PL2303, CDC.
    implementation("com.github.mik3y:usb-serial-for-android:3.12.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.7.0")
}

apply(from = file("tauri.build.gradle.kts"))
