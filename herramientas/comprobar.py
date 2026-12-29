# comprobar.py LAB MOD.smod [--build] : compila el mod para Android como el servidor del teléfono.
import os, sys, subprocess, zipfile
from pathlib import Path
lab, mod = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
full = "--build" in sys.argv
sent, unpacked = mod.stat().st_size, sum(i.file_size for i in zipfile.ZipFile(mod).infolist())
print(f"file {sent / 2**20:.3f} of 32 MiB, unpacked {unpacked / 1e6:.3f} of 64 MB")
if sent > 32 << 20 or unpacked > 64_000_000:
    sys.exit("TOO BIG for the compile server")
root = lab / "andr/src"
os.chdir(root)
sys.path[:0] = [str(root / "tools"), str(root / "packaging/android")]
os.environ.update(
    RUSTUP_TOOLCHAIN=(root / "tools/ci/rust-version").read_text().strip(),
    PATH=f"{Path.home()}/.cargo/bin:{os.environ['PATH']}", CARGO_NET_OFFLINE="true",
    ANDROID_NDK_HOME=str(next((lab / "ndk").glob("android-ndk-*"))), ANDROID_HOME=str(lab / "ndk"),
    RUSTFLAGS="-C prefer-dynamic", RUSTC_WRAPPER="", SUNRISE_UNSTAGED_SOURCE=str(lab / "andr/staging/stage-in"),
    SUNRISE_GAME_BUILD_ID=subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
    SUNRISE_ANDROID_PATCH=str(root / "target/host-tools/release/sunrise-android-patch"),
    SUNRISE_ANDROID_PATCH_HOME=str(lab / "andr/ph"))
import android_native_sdk, build_apk
real = build_apk.build_library
class Checked(Exception): pass
def build(profile, ndk, sdk, abi, packages, **kwargs):
    if full:
        return real(profile, ndk, sdk, abi, packages, **kwargs)
    real(profile, ndk, sdk, abi, [p for p in packages if p != "sunrise-android"], check=True)
    raise Checked
build_apk.build_library = build
try:
    android_native_sdk.mods(lab / "andr/out" / mod.stem, [mod], "quick", "arm64-v8a")
except Checked:
    pass
print("ANDROID OK")
