plugins {
    id("com.android.application")
}

// Signing: set PARSIMONIA_KEYSTORE (+ _PASSWORD, _ALIAS, _KEY_PASSWORD) to use a private key.
// Without them the build uses the keystore committed in this repo, whose password is public:
// it only keeps the signature stable between builds so updates install over each other.
val privateStore: String? = System.getenv("PARSIMONIA_KEYSTORE")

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
        create("shared") {
            storeFile = if (privateStore != null) file(privateStore) else rootProject.file("parsimonia-public.keystore")
            storePassword = System.getenv("PARSIMONIA_KEYSTORE_PASSWORD") ?: "parsimonia"
            keyAlias = System.getenv("PARSIMONIA_KEYSTORE_ALIAS") ?: "parsimonia"
            keyPassword = System.getenv("PARSIMONIA_KEYSTORE_KEY_PASSWORD") ?: "parsimonia"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName("shared")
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
