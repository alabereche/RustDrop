# Keep JNI bridge methods and class name intact
-keep class com.rustdrop.app.RustBridge { *; }
-keepclasseswithmembernames class com.rustdrop.app.RustBridge {
    native <methods>;
}

# Fix lifecycle-runtime-compose 2.8 + Compose 1.6 reflective lookup crash under R8
-keep class androidx.compose.ui.platform.AndroidCompositionLocals_androidKt {
    public static *** getLocalLifecycleOwner();
}
-keep class androidx.lifecycle.compose.LocalLifecycleOwnerKt { *; }

# Keep AndroidViewModel reflective constructors
-keepclassmembers class * extends androidx.lifecycle.AndroidViewModel {
    <init>(android.app.Application);
    <init>(android.app.Application, androidx.lifecycle.SavedStateHandle);
}
-keep class com.rustdrop.app.ui.MainViewModel { *; }
-keep class com.rustdrop.app.engine.VaultAuthHelper { *; }
-keep class androidx.biometric.** { *; }

# Keep Kotlin coroutines main dispatcher factories
-keep class * implements kotlinx.coroutines.internal.MainDispatcherFactory { *; }
-keep class * implements kotlinx.coroutines.CoroutineExceptionHandler { *; }

# Keep kotlinx.serialization DTOs
-keepattributes *Annotation*, InnerClasses, Signature
-dontnote kotlinx.serialization.AnnotationsKt
-keepclassmembers class kotlinx.serialization.json.** {
    *** Companion;
}
-keepclasseswithmembers class kotlinx.serialization.json.** {
    kotlinx.serialization.KSerializer serializer(...);
}
-keep,includedescriptorclasses class com.rustdrop.app.data.**$$serializer { *; }
-keepclassmembers class com.rustdrop.app.data.** {
    *** Companion;
}
-keep class com.rustdrop.app.data.** { *; }

# Keep Coil clean
-dontwarn okhttp3.**
-dontwarn okio.**
