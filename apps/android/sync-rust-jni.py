"""Rebuild the Android Rust libraries and their Kotlin bindings."""

from pathlib import Path
import subprocess
import sys


def main():
    android_dir = Path(__file__).resolve().parent
    repo = android_dir.parents[1]
    sources = android_dir / "app" / "src" / "main"
    jni_libs = sources / "jniLibs"
    generated = sources / "generated"
    target_dir = repo / "target"
    host_lib = {
        "win32": "ollo_ffi.dll",
        "darwin": "libollo_ffi.dylib",
    }.get(sys.platform, "libollo_ffi.so")

    subprocess.run(
        [
            "cargo", "ndk", "--platform", "31",
            "-t", "arm64-v8a", "-t", "armeabi-v7a", "-t", "x86_64",
            "-o", str(jni_libs), "build", "--locked", "--release", "-p", "ollo-ffi",
        ],
        cwd=repo,
        check=True,
    )
    # UniFFI reads the host debug library because release ELF files omit .symtab.
    subprocess.run(
        ["cargo", "build", "--locked", "--target-dir", str(target_dir), "-p", "ollo-ffi"],
        cwd=repo,
        check=True,
    )
    subprocess.run(
        [
            "cargo", "run", "--locked", "--target-dir", str(target_dir),
            "-p", "ollo-ffi", "--features", "cli", "--bin", "uniffi-bindgen", "--",
            "generate", str(target_dir / "debug" / host_lib),
            "--config", str(android_dir / "uniffi.toml"),
            "--language", "kotlin", "--out-dir", str(generated), "--no-format",
        ],
        cwd=repo,
        check=True,
    )
    bindings = generated / "uniffi" / "ollo_ffi" / "ollo_ffi.kt"
    lines = bindings.read_text(encoding="utf-8").splitlines()
    source = "\n".join(line.rstrip() for line in lines).rstrip() + "\n"
    bindings.write_text(source, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
