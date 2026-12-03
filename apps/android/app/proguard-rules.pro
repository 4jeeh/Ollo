# Keep UniFFI JNA bindings intact in release APKs
-keep class com.sun.jna.** { *; }
-keep class uniffi.ollo_ffi.** { *; }
