#!/usr/bin/env bash
# Builds the game and its installer for the system this runs on, into dist/:
# macOS .dmg (both processor kinds), Windows setup .exe (needs Inno Setup 6), Linux .deb and .rpm (the latter needs rpmbuild).
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
docs=(README.md LICENSE THIRD_PARTY.txt)
rm -rf dist; mkdir dist

case "$(uname -s)" in
Darwin)
  export MACOSX_DEPLOYMENT_TARGET=11.0
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --release --locked -p client -p server --target aarch64-apple-darwin --target x86_64-apple-darwin
  app="dist/disk/Age of Nations.app/Contents"
  mkdir -p "$app/MacOS" "$app/Resources"
  for p in ageofnations server; do lipo -create target/{aarch64,x86_64}-apple-darwin/release/$p -output "$app/MacOS/$p"; done
  codesign --force --sign - "$app/MacOS/server"
  cp -R assets "${docs[@]}" packaging/icon.icns "$app/Resources/"
  sed "s/@VERSION@/$version/" packaging/Info.plist > "$app/Info.plist"
  # Signed without an Apple account: Apple processors run nothing unsigned.
  codesign --force --sign - "dist/disk/Age of Nations.app"
  ln -s /Applications dist/disk/Applications
  hdiutil create -volname "Age of Nations" -srcfolder dist/disk -format UDZO "dist/AgeOfNations-$version-macos.dmg"
  rm -r dist/disk ;;

Linux)
  cargo build --release --locked -p client -p server
  root=dist/root lib=dist/root/usr/lib/ageofnations
  mkdir -p $lib $root/usr/{bin,share/{applications,icons/hicolor/512x512/apps,doc/ageofnations}}
  install -m755 target/release/ageofnations $lib/
  cp -R assets $lib/
  ln -s ../lib/ageofnations/ageofnations $root/usr/bin/ageofnations
  install -m755 target/release/server $root/usr/bin/ageofnations-server
  cp packaging/ageofnations.desktop $root/usr/share/applications/
  cp packaging/icon.png $root/usr/share/icons/hicolor/512x512/apps/ageofnations.png
  cp "${docs[@]}" $root/usr/share/doc/ageofnations/
  chmod -R u=rwX,go=rX $root

  rpmbuild -bb packaging/ageofnations.spec --define "version $version" --define "root $PWD/$root" --define "_topdir $PWD/dist/rpm"
  mv dist/rpm/RPMS/x86_64/*.rpm "dist/AgeOfNations-$version-linux.rpm"

  mkdir $root/DEBIAN
  sed "s/@VERSION@/$version/; s/@SIZE@/$(du -sk $root | cut -f1)/" packaging/control > $root/DEBIAN/control
  # xz, because older Debian cannot unpack Ubuntu's own default.
  dpkg-deb --root-owner-group -Zxz -b $root "dist/AgeOfNations-$version-linux.deb"

  # For every other Linux, and for who hosts a server.
  mkdir dist/ageofnations
  cp -R assets "${docs[@]}" target/release/{ageofnations,server} dist/ageofnations/
  tar -C dist -czf "dist/AgeOfNations-$version-linux.tar.gz" ageofnations
  rm -r $root dist/rpm dist/ageofnations ;;

MINGW* | MSYS*)
  # Built in, or the game would need Microsoft's C++ runtime installed first.
  RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --locked -p client -p server
  iscc=$(command -v iscc || echo "/c/Program Files (x86)/Inno Setup 6/ISCC.exe")
  MSYS2_ARG_CONV_EXCL="*" "$iscc" "/DVersion=$version" packaging/windows.iss ;;

*) echo "No installer for $(uname -s)" >&2; exit 1 ;;
esac
ls -l dist
