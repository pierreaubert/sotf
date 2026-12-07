import groovy.json.JsonSlurper
import java.io.ByteArrayOutputStream
import javax.inject.Inject

plugins {
    id("com.android.application")
}

val workspace = rootProject.layout.projectDirectory.dir("../../../..")
val workspaceVersion = providers.fileContents(workspace.file("Cargo.toml")).asText.get()
    .substringAfter("[workspace.package]").lineSequence()
    .first { it.startsWith("version = ") }.substringAfter('"').substringBefore('"')
// The player links Android's native MIDI library, introduced in API 29.
val apiFloor = 29
val requestedAbis = (providers.gradleProperty("sotfAbis").orNull
    ?: System.getenv("SOTF_ANDROID_ABIS")
    ?: "arm64-v8a")
    .split(',')
    .map(String::trim)
    .filter(String::isNotEmpty)

val keystoreFile = System.getenv("ANDROID_KEYSTORE_FILE")?.takeIf(String::isNotBlank)
val keystorePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
val keyAlias = System.getenv("ANDROID_KEY_ALIAS")
val keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
val hasReleaseSigning = keystoreFile != null
    && !keystorePassword.isNullOrBlank()
    && !keyAlias.isNullOrBlank()
    && !keyPassword.isNullOrBlank()

android {
    namespace = "org.spinorama.sotf"
    compileSdk = 36
    ndkVersion = "27.2.12479018"
    defaultConfig {
        applicationId = "org.spinorama.sotf"
        minSdk = apiFloor
        targetSdk = 36
        versionName = workspaceVersion
        val (major, minor, patch) = workspaceVersion.split('.').map(String::toInt)
        versionCode = major * 1_000_000 + minor * 1_000 + patch
        ndk { abiFilters.addAll(requestedAbis) }
    }
    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = file(keystoreFile!!)
                storePassword = keystorePassword
                this.keyAlias = keyAlias
                this.keyPassword = keyPassword
            }
        }
    }
    buildTypes {
        getByName("release") {
            isMinifyEnabled = false
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }
}

abstract class BuildAndroidPlayer : DefaultTask() {
    @get:Internal abstract val workspaceDirectory: DirectoryProperty
    @get:Internal abstract val ndkDirectory: DirectoryProperty
    @get:Input abstract val releaseBuild: Property<Boolean>
    @get:Input abstract val apiLevel: Property<Int>
    @get:Input abstract val abis: ListProperty<String>
    @get:OutputDirectory abstract val javaSources: DirectoryProperty
    @get:OutputDirectory abstract val nativeLibraries: DirectoryProperty
    @get:Inject abstract val commands: ExecOperations
    @get:Inject abstract val files: FileSystemOperations

    @TaskAction fun build() {
        val directory = workspaceDirectory.get().asFile
        val metadata = ByteArrayOutputStream()
        commands.exec {
            workingDir(directory)
            commandLine("cargo", "metadata", "--locked", "--format-version", "1",
                "--filter-platform", "aarch64-linux-android")
            standardOutput = metadata
        }
        val graph = JsonSlurper().parse(metadata.toByteArray()) as Map<*, *>
        val packages = (graph["packages"] as List<*>).filterIsInstance<Map<*, *>>()
        val launcher = packages.single { it["name"] == "sotf-android" }
        val nodes = (graph["resolve"] as Map<*, *>)["nodes"] as List<*>
        val node = nodes.filterIsInstance<Map<*, *>>().single { it["id"] == launcher["id"] }
        val dependencies = node["dependencies"] as List<*>
        val backend = packages.single { it["name"] == "gpui-android" && it["id"] in dependencies }
        val bridge = File(backend["manifest_path"] as String).parentFile.resolve("android/src/main/java")
        check(bridge.resolve("dev/gpui/mobile/GpuiActivity.java").isFile) { "Missing GPUI activity under $bridge" }
        files.sync {
            from(bridge)
            into(javaSources)
        }
        commands.exec {
            workingDir(directory)
            environment("ANDROID_NDK_HOME", ndkDirectory.get().asFile.absolutePath)
            val ndkCmd = mutableListOf("cargo", "ndk")
            for (abi in abis.get()) {
                ndkCmd.add("-t")
                ndkCmd.add(abi)
            }
            ndkCmd.addAll(listOf(
                "-P", apiLevel.get().toString(),
                "-o", nativeLibraries.get().asFile.absolutePath,
                "build", "--locked", "--lib", "-p", "sotf-android"
            ))
            commandLine(ndkCmd)
            if (releaseBuild.get()) {
                args("--release")
            } else {
                // The API 36 emulator crashes in its Vulkan driver when wgpu names GPU objects.
                args("--config", "profile.dev.package.sotf-wgpu-types.debug-assertions=false")
            }
        }
    }
}

androidComponents.onVariants { variant ->
    val build = tasks.register<BuildAndroidPlayer>("build${variant.name.replaceFirstChar(Char::uppercaseChar)}Rust") {
        workspaceDirectory.set(workspace)
        ndkDirectory.set(androidComponents.sdkComponents.ndkDirectory)
        apiLevel.set(apiFloor)
        abis.set(requestedAbis)
        releaseBuild.set(variant.buildType == "release")
        javaSources.set(layout.buildDirectory.dir("generated/gpui/${variant.name}/java"))
        nativeLibraries.set(layout.buildDirectory.dir("generated/rust/${variant.name}/jniLibs"))
        // Cargo fingerprints the Rust sources, including path dependencies outside this Gradle project.
        outputs.upToDateWhen { false }
    }
    variant.sources.java?.addGeneratedSourceDirectory(build, BuildAndroidPlayer::javaSources)
    variant.sources.jniLibs?.addGeneratedSourceDirectory(build, BuildAndroidPlayer::nativeLibraries)
}
