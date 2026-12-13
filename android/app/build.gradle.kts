plugins {
    id("com.android.application")
}

// Release signing comes ONLY from environment variables: PARSIMONIA_KEYSTORE (path), PARSIMONIA_KEYSTORE_PASSWORD,
// PARSIMONIA_KEYSTORE_ALIAS, PARSIMONIA_KEYSTORE_KEY_PASSWORD. Without them the build is signed with the Android
// debug key and named "PARSIMONIA-test-INSECURE.apk": never distribute it. No key is kept in the repository.
val ksPath: String? = System.getenv("PARSIMONIA_KEYSTORE")
val ksStorePass: String? = System.getenv("PARSIMONIA_KEYSTORE_PASSWORD")
val ksAlias: String? = System.getenv("PARSIMONIA_KEYSTORE_ALIAS")
val ksKeyPass: String? = System.getenv("PARSIMONIA_KEYSTORE_KEY_PASSWORD")
val hasReleaseKey = !ksPath.isNullOrBlank() && file(ksPath).isFile &&
    !ksStorePass.isNullOrEmpty() && !ksKeyPass.isNullOrEmpty() && !ksAlias.isNullOrBlank()

android {
    namespace = "tf.trom.parsimonia"
    compileSdk = 35

    defaultConfig {
        applicationId = "tf.trom.parsimonia"
        minSdk = 26
        targetSdk = 34
        versionCode = 3
        versionName = "0.3.1"
    }

    signingConfigs {
        if (hasReleaseKey) {
            create("release") {
                storeFile = file(ksPath!!)
                storePassword = ksStorePass
                keyAlias = ksAlias
                keyPassword = ksKeyPass
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = if (hasReleaseKey) signingConfigs.getByName("release") else signingConfigs.getByName("debug")
        }
    }

    if (!hasReleaseKey) {
        applicationVariants.all {
            if (buildType.name == "release") {
                outputs.all {
                    (this as com.android.build.gradle.internal.api.BaseVariantOutputImpl).outputFileName =
                        "PARSIMONIA-test-INSECURE.apk"
                }
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }
}
