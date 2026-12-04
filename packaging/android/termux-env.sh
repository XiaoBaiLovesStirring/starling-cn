#!/data/data/com.termux/files/usr/bin/bash
# Termux (Android aarch64) build environment for Starling.
#
# Uses Termux's native ARM NDK (the `ndk-multilib` package) through a shim
# directory tree at ~/Android/Sdk/ndk/28.2.13676358. Every "x86_64" path the
# project's build_apk.py expects is a symlink to a Termux ARM tool, so nothing
# is downloaded and no x86-64 binary is ever run.
#
# Usage:
#   source packaging/android/termux-env.sh
#   python packaging/android/build_apk.py --abi arm64-v8a --dev

export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"

# JDK 25 (javac / keytool / d8)
export JAVA_HOME="$PREFIX/lib/jvm/java-25-openjdk"
export PATH="$JAVA_HOME/bin:$PREFIX/bin:$HOME/.cargo/bin:$PATH"

# Host tag the project looks for; our shim tree uses the same name.
NDK_PRE="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64"
NDK_BIN="$NDK_PRE/bin"

# The source is an extracted tarball, not a git checkout, so crates/horizon-mod-host/build.rs
# cannot run `git rev-parse HEAD`. Give it a stable 40-hex build id instead.
export HORIZON_GAME_BUILD_ID="${HORIZON_GAME_BUILD_ID:-0000000000000000000000000000000000000000}"

# Point Rust's android target at the shim compilers (cargo-ndk also sets these,
# but exporting them keeps plain `cargo build --target` working too).
for t in \
  aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android; do
  up=$(echo "$t" | tr '-' '_')
  case "$t" in
    aarch64-linux-android)      cc="$NDK_BIN/aarch64-linux-android26-clang" ;;
    armv7-linux-androideabi)    cc="$NDK_BIN/armv7a-linux-androideabi26-clang" ;;
    i686-linux-android)         cc="$NDK_BIN/i686-linux-android26-clang" ;;
    x86_64-linux-android)       cc="$NDK_BIN/x86_64-linux-android26-clang" ;;
  esac
  [ -x "$cc" ] || continue
  export "CC_$up=$cc"
  export "CXX_$up=${cc}++"
  export "AR_$up=$NDK_BIN/llvm-ar"
  upcase=$(printf '%s' "$up" | tr 'a-z' 'A-Z')
  export "CARGO_TARGET_${upcase}_LINKER=$cc"
done

# Termux's own clang defaults to a Termux sysroot; the shim wrappers already
# pass --target=aarch64-linux-android<api>, so no extra flags are needed here.

echo "Termux build env ready:"
echo "  ANDROID_HOME    = $ANDROID_HOME"
echo "  ANDROID_NDK_HOME= $ANDROID_NDK_HOME"
echo "  JAVA_HOME       = $JAVA_HOME"
echo "  java            = $(java -version 2>&1 | head -1)"
echo "  cargo-ndk       = $(cargo ndk --version 2>/dev/null || echo 'missing')"

# APK signing: set these yourself, they are NOT in the repository.
# The keystore and its passwords stay local (see .gitignore):
#   export HORIZON_ANDROID_KEYSTORE=/path/to/your.jks
#   export HORIZON_ANDROID_KEY_ALIAS=your-alias
#   export HORIZON_ANDROID_STORE_PASSWORD=...
#   export HORIZON_ANDROID_KEY_PASSWORD=...
# Or put them in an untracked file and source it:
SIGN_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "$SIGN_DIR/signing.local.sh" ]; then
  . "$SIGN_DIR/signing.local.sh"
  echo "  signing         = $(basename "${HORIZON_ANDROID_KEYSTORE:-none}")"
fi
