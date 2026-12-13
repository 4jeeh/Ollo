plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "dev.ollo.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.ollo.app"
        minSdk = 31
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
    }

    sourceSets["main"].java.srcDir("src/main/generated")
}

tasks.withType<Test>().configureEach {
    val library = System.mapLibraryName("ollo_ffi")
    val path = providers.systemProperty("jna.library.path").orNull
        ?: providers.gradleProperty("OLLO_FFI_LIB_DIR")
            .orElse(providers.environmentVariable("OLLO_FFI_LIB_DIR")).orNull?.let { file(it).absolutePath }
        ?: listOf("debug", "release").map { rootProject.file("../../target/$it") }
            .firstOrNull { it.resolve(library).isFile }?.absolutePath
    if (path != null) {
        systemProperty("jna.library.path", path)
        inputs.files(path.split(File.pathSeparator).map { File(it, library) }.filter { it.isFile })
    }
}

tasks.matching { it.name == "preReleaseBuild" }.configureEach {
    val libraries = android.defaultConfig.ndk.abiFilters.map { file("src/main/jniLibs/$it/libollo_ffi.so") }
    doFirst {
        val missing = libraries.filterNot { it.isFile }
        check(missing.isEmpty()) {
            "Missing release libraries: ${missing.joinToString()}. " +
                "Run scripts/build-android-ffi.ps1 or scripts/build-android-ffi.sh first."
        }
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.material3)

    implementation(libs.jna) {
        isTransitive = false
        artifact {
            name = "jna"
            type = "aar"
        }
    }

    testImplementation(libs.jna)
    testImplementation(libs.junit)
}
