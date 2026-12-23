plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.compose.compiler)
    id("com.google.devtools.ksp") version "2.3.14"
    kotlin("plugin.serialization") version "2.5.0"

    `maven-publish`
}

publishing {
    publications {
        register<MavenPublication>("release") {
            groupId = "strata.core"
            artifactId = "core"
            version = "1.0.24"

            // Use the Android component instead of Java
            afterEvaluate { from(components["release"]) }
        }
    }
}

dependencies {
    api(libs.commons.math3)
    implementation(libs.guava)
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.ui)
    implementation(libs.androidx.ui.graphics)
    implementation(libs.androidx.ui.tooling.preview)
    implementation(libs.androidx.material3)
    implementation(libs.androidx.constraintlayout)
    implementation(libs.androidx.appcompat)
    testImplementation(libs.junit)
    androidTestImplementation(libs.androidx.junit)
    androidTestImplementation(libs.androidx.espresso.core)
    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.ui.test.junit4)
    debugImplementation(libs.androidx.ui.tooling)
    debugImplementation(libs.androidx.ui.test.manifest)

    // Lynx dependencies
    implementation(libs.lynx)
    implementation(libs.lynx.jssdk)
    implementation(libs.lynx.trace)

    implementation(libs.lynx.service.log)
    implementation(libs.lynx.service.http)
    implementation(libs.lynx.service.image)
    implementation(libs.lynx.xelement)
    implementation(libs.lynx.xelement.input)

    implementation(libs.primjs)
    implementation(libs.fresco)
    implementation(libs.animated.gif)
    implementation(libs.animated.webp)
    implementation(libs.webpsupport)
    implementation(libs.animated.base)
    implementation(libs.okhttp)

    // Strata dependencies
    implementation(libs.dagger.compiler)
    ksp(libs.dagger.compiler)
    implementation(libs.kotlinx.serialization.json)
    implementation(kotlin("reflect"))

}

// Specify Java compatibility within the Android block
android {
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }
    namespace = "strata.core"

    // Add other necessary Android configuration
    defaultConfig {
        minSdk = 24 // Define appropriate minimum SDK
        // consumerProguardFiles("consumer-rules.pro")
    }

    // This is required for publishing Android libraries
    publishing {
        singleVariant("release") {
            withSourcesJar()
            withJavadocJar()
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }
    kotlin { jvmToolchain(21) }

    testOptions {
        unitTests.all {
            it.maxHeapSize = "1g"
            it.testLogging {
                events("passed", "skipped", "failed")
            }
        }
    }
}
