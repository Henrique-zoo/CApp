// Configuração Android do msal_auth 3.5.3 para o AGP do aplicativo.
// O módulo é compilado a partir do código distribuído no pub.dev.
plugins {
    id("com.android.library")
}

val msalAuthAndroidDir: File by extra

// O repositório também precisa estar disponível quando o app resolve as
// dependências transitivas do SDK da Microsoft.
rootProject.allprojects {
    repositories {
        maven {
            url = uri("https://pkgs.dev.azure.com/MicrosoftDeviceSDK/DuoSDK-Public/_packaging/Duo-SDK-Feed/maven/v1")
        }
    }
}

android {
    namespace = "com.example.msal_auth"
    compileSdk = 36

    defaultConfig {
        minSdk = 21
        consumerProguardFiles(msalAuthAndroidDir.resolve("consumer-rules.pro"))
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

androidComponents.finalizeDsl { library ->
    library.sourceSets.named("main") {
        manifest.srcFile(msalAuthAndroidDir.resolve("src/main/AndroidManifest.xml"))
        kotlin.srcDir(msalAuthAndroidDir.resolve("src/main/kotlin"))
    }
}

dependencies {
    implementation("com.microsoft.identity.client:msal:8.3.+")
    implementation("com.google.code.gson:gson:2.14.0")
}
