plugins {
    id("com.android.application")
    // START: FlutterFire Configuration
    id("com.google.gms.google-services")
    // END: FlutterFire Configuration
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

val releaseSigning = listOf(
    "CAPP_RELEASE_KEYSTORE",
    "CAPP_RELEASE_STORE_PASSWORD",
    "CAPP_RELEASE_KEY_ALIAS",
    "CAPP_RELEASE_KEY_PASSWORD",
).associateWith { providers.environmentVariable(it).orNull?.takeIf(String::isNotBlank) }
val signRelease = releaseSigning.values.any { it != null }
if (signRelease) {
    val missing = releaseSigning.filterValues { it == null }.keys
    require(missing.isEmpty()) { "Complete a configuração da assinatura: ${missing.joinToString()}." }
}

android {
    namespace = "br.com.capp"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        // TODO: Specify your own unique Application ID (https://developer.android.com/studio/build/application-id.html).
        applicationId = "br.com.capp"
        // You can update the following values to match your application needs.
        // For more information, see: https://flutter.dev/to/review-gradle-config.
        minSdk = flutter.minSdkVersion
        targetSdk = flutter.targetSdkVersion
        // Uses the version code from pubspec.yaml. When using split APKs, 1000 * ABI_VERSION
        // is added automatically by Flutter. (https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)
        // You can force using the value of versionCode by specifying the `-P force-version-code-ignoring-abi=true`
        // flag during build.
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    signingConfigs {
        if (signRelease) {
            create("release") {
                storeFile = file(releaseSigning.getValue("CAPP_RELEASE_KEYSTORE")!!)
                storePassword = releaseSigning.getValue("CAPP_RELEASE_STORE_PASSWORD")
                keyAlias = releaseSigning.getValue("CAPP_RELEASE_KEY_ALIAS")
                keyPassword = releaseSigning.getValue("CAPP_RELEASE_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("release")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}
