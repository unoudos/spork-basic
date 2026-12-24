plugins { kotlin("multiplatform") version "2.2.20" }
repositories { mavenCentral() }
kotlin {
    compilerOptions {
        optIn.addAll("kotlinx.cinterop.ExperimentalForeignApi", "kotlin.time.ExperimentalTime", "kotlin.experimental.ExperimentalNativeApi", "kotlin.io.encoding.ExperimentalEncodingApi", "kotlin.concurrent.atomics.ExperimentalAtomicApi")
    }
    iosSimulatorArm64 { binaries { executable("hola_ios") { entryPoint = "main" } } }
}
