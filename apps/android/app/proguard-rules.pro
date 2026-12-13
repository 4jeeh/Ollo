# Keep UniFFI JNA bindings intact in release APKs
-keep class com.sun.jna.** { *; }
-keep class uniffi.ollo_ffi.** { *; }

# JNA bundles desktop AWT hooks not present in Android runtime
-dontwarn java.awt.Component
-dontwarn java.awt.GraphicsEnvironment
-dontwarn java.awt.HeadlessException
-dontwarn java.awt.Window
