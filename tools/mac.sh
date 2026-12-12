#!/bin/sh
# Build a self-contained macOS bundle with upstream SDL2 or Homebrew SDL2-compat.
set -eu
cd "$(dirname "$0")/.."
sdl2="${SDL2_HOME:-/opt/homebrew/opt/sdl2}"
sdl3="${SDL3_HOME:-/opt/homebrew/opt/sdl3}"
export LIBRARY_PATH="$sdl2/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --locked --release --features desktop --bin the-other-knock
target_dir="${CARGO_TARGET_DIR:-target}"
tmp=$(mktemp -d "$target_dir/knock-bundle.XXXXXX")
# Only remove our own temporary staging directory.
trap 'rm -rf "$tmp"' EXIT
name="替我回家.app"
app="$tmp/$name"
contents="$app/Contents"
bin="$contents/MacOS/Knock"
libs="$contents/Frameworks"
res="$contents/Resources"
icons="$tmp/Needle.iconset"
mkdir -p "$contents/MacOS" "$libs" "$res" "$icons" dist
cp "$target_dir/release/the-other-knock" "$bin"
cp -L "$sdl2/lib/libSDL2-2.0.0.dylib" "$libs/libSDL2-2.0.0.dylib"
if [ "${UPSTREAM_SDL:-0}" = 0 ]; then
    cp -L "$sdl3/lib/libSDL3.dylib" "$libs/libSDL3.dylib"
    cp "$sdl3/LICENSE.txt" "$res/SDL3-LICENSE.txt"
fi
cp "$sdl2/LICENSE.txt" "$res/SDL2-LICENSE.txt"
cp docs/PLAY.txt "$res/"
cp assets/Mirui-LICENSE.txt assets/fonts/OFL.txt "$res/"
# SDL2-compat opens libSDL3.dylib next to its own binary.
original=$(otool -L "$bin" | awk '/libSDL2-2.0.0.dylib/ {print $1; exit}')
test -n "$original"
install_name_tool -change "$original" "@executable_path/../Frameworks/libSDL2-2.0.0.dylib" "$bin"
for d in 16 32 128 256 512; do
    retina=$((2*d))
    sips -s format png -z "$d" "$d" assets/needle.svg --out "$icons/icon_${d}x${d}.png" >/dev/null
    sips -s format png -z "$retina" "$retina" assets/needle.svg --out "$icons/icon_${d}x${d}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$res/Needle.icns"
cat >"$contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
    <key>CFBundleIdentifier</key><string>io.github.w-mai.the-other-knock</string>
    <key>CFBundleExecutable</key><string>Knock</string>
    <key>CFBundleName</key><string>替我回家</string>
    <key>CFBundleDisplayName</key><string>替我回家</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleIconFile</key><string>Needle.icns</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>CFBundleShortVersionString</key><string>1.0.0</string>
    <key>CFBundleDevelopmentRegion</key><string>zh_CN</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSPrincipalClass</key><string>NSApplication</string>
</dict></plist>
PLIST
plutil -lint "$contents/Info.plist"
for file in "$libs/"*.dylib; do
    codesign --force --sign - --timestamp=none "$file"
done
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict --deep "$app"
ditto "$app" "dist/$name"
codesign --verify --strict --deep "dist/$name"
printf '%s\n' "dist/$name"
arch=$(uname -m)
if [ "$arch" = x86_64 ]; then arch=x64; fi
ditto -c -k --keepParent "dist/$name" "dist/The-Other-Knock-macOS-$arch.zip"
