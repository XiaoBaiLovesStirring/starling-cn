# Building Starling on Termux (Android aarch64)

The project's `packaging/android/build_apk.py` is written for a desktop host: it
expects an x86-64 NDK under `toolchains/llvm/prebuilt/linux-x86_64` and the
x86-64 `aapt2` / `zipalign` in `build-tools`. On an Android phone those binaries
cannot run. This setup replaces all of them with **Termux's native ARM tools**
and downloads no x86-64 binary at all.

## What was installed (all native ARM, via `pkg`)

| Package | Why |
| --- | --- |
| `ndk-multilib` | Termux's ARM cross-compiler for Android targets (NDK r30). Provides `aarch64-linux-android-clang`, sysroot libs and `libclang_rt.builtins-aarch64-android.a`. |
| `ndk-sysroot` | Android API headers (`android/native_activity.h`, …). Installed automatically with `ndk-multilib`. |
| `rust-src` | `build_apk.py` runs `-Zbuild-std`, which needs the std sources. |
| `openjdk-25` | `javac`, `keytool`, `d8` for the APK's Java step. |
| `aapt2`, `zipalign` | Already present as ARM binaries; linked into `build-tools/35.0.0`. |
| `cargo-ndk` 4.1.2 | Built from the USTC mirror with `CARGO_NDK_ON_ANDROID=1`. |

## The NDK shim tree

`~/Android/Sdk/ndk/28.2.13676358/` is a **symlink-only** tree that reproduces the
layout `build_apk.py` expects, pointing at Termux's tools:

```
ndk/28.2.13676358/
  source.properties                       # Pkg.Revision = 28.2.13676358
  toolchains/llvm/prebuilt/linux-x86_64/
    bin/llvm-{ar,nm,strip,readelf,objdump,ranlib}   -> $PREFIX/bin/llvm-*
    bin/<triple><api>-clang{,++}                     -> $PREFIX/bin/<triple>-clang{,++}
    lib/clang/21/lib/linux/libclang_rt.builtins-aarch64-android.a  (copied)
    sysroot/usr/lib/aarch64-linux-android/libc++_shared.so         (symlink)
```

Nothing here is a real NDK download; every executable is Termux's own ARM build.

## build-tools

`~/Android/Sdk/build-tools/35.0.0/`:
- `aapt2`, `zipalign`, `aidl` are **symlinks to the Termux ARM versions**.
- The original x86-64 files were moved to `build-tools/35.0.0/.x86_backup/`.
- `d8` is a shell script that runs `lib/d8.jar` on the JDK, so it works as-is.

## Build

```sh
source packaging/android/termux-env.sh
python packaging/android/build_apk.py --abi arm64-v8a --dev
```

`termux-env.sh` sets `ANDROID_HOME`, `ANDROID_NDK_HOME`, `JAVA_HOME`, the
per-target `CC_*` / `AR_*` / `CARGO_TARGET_*_LINKER` variables, and puts the JDK
and `~/.cargo/bin` on `PATH`.

## Caveats

- **First build is very long.** The workspace has 77+ crates (Wasmtime, wgpu);
  a full compile on a phone can take hours and needs a lot of RAM. Prefer
  `--profile quick` and build a single package with `cargo ndk … check -p <crate>`
  while iterating.
- `-Zbuild-std` rebuilds the standard library for the Android target; it works
  because `rust-src` is installed, but it adds a lot to the first build.
- Only `arm64-v8a` was exercised end to end (the ARMv7/x86 shim links exist but
  are untested).
