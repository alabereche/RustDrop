# Keep JNI bridge methods and class name intact
-keep class com.rustdrop.app.RustBridge { *; }
-keepclasseswithmembernames class com.rustdrop.app.RustBridge {
    native <methods>;
}

# Keep kotlinx.serialization DTOs
-keepattributes *Annotation*, InnerClasses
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
