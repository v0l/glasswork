plugins {
    id("com.android.application") version "8.7.0"
    id("org.jetbrains.kotlin.android") version "1.9.22"
}

layout.buildDirectory.set(file(providers.gradleProperty("buildOut").get()))

android {
    namespace = "dev.glasswork.gamesdemo"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.glasswork.gamesdemo"
        minSdk = 26
        targetSdk = 34
    }

    sourceSets.getByName("main") {
        manifest.srcFile("AndroidManifest.xml")
        java.srcDir("../../../android")
        res.srcDir("res")
        jniLibs.srcDir(providers.gradleProperty("jniLibs").get())
    }

    packaging.jniLibs.useLegacyPackaging = true

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions.jvmTarget = "17"
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.6.1")
    implementation("androidx.games:games-activity:4.4.0")
}
