.POSIX:

# Cargo binary
CARGO = cargo

RELEASE_APK = target/android-artifacts/release/apk/darkfi-app.apk
DEBUG_APK = target/android-artifacts/debug/apk/darkfi-app.apk

# zkas compiler binary
ZKAS = ../../zkas

# zkas circuits
PROOFS_SRC = $(shell find ../../src/event_graph -type f -name '*.zk')
PROOFS_BIN = $(PROOFS_SRC:=.bin)

ADB_DEVICE_INST =
ADB_DEVICE_LOG  =

SRC = \
	app.sql \
	build.rs \
	Cargo.lock \
	Cargo.toml \
	Dockerfile \
	$(shell find assets -type f) \
	$(shell find src -type f)

RELEASE_FEATURES = --features=schema-app,enable-filelog,enable-plugin-darkirc,enable-plugin-drk
DEBUG_FEATURES = --features=schema-app,enable-filelog,enable-plugin-darkirc,enable-plugin-drk

#DEV_FEATURES = --features=enable-filelog,enable-netdebug,emulate-android
#DEV_FEATURES = --features=enable-filelog,enable-netdebug,enable-plugins
DEV_FEATURES = --features=schema-app,enable-filelog,enable-netdebug,enable-plugin-darkirc,enable-plugin-drk

default: build-release
	./darkfi-app

VERSION = 0.4
BUILD_DIR = build

# Platform release builds

macos: $(SRC) $(PROOFS_BIN) fonts assets/forest_1920x1080.ivf
	$(CARGO) build --no-default-features --release --target aarch64-apple-darwin $(RELEASE_FEATURES)
	$(CARGO) build --no-default-features --release --target x86_64-apple-darwin $(RELEASE_FEATURES)
	lipo -create target/aarch64-apple-darwin/release/darkfi-app target/x86_64-apple-darwin/release/darkfi-app -output darkfi-app.macos

linux: build-release
	-mv darkfi-app darkfi-app.linux

win64-msvc: $(SRC) $(PROOFS_BIN) fonts assets/forest_1920x1080.ivf
	PATH="$(shell pwd)/release/win:$$PATH" RUSTFLAGS="-C target-feature=+crt-static" $(CARGO) xwin build --no-default-features --release --target x86_64-pc-windows-msvc $(RELEASE_FEATURES)
	-mv target/x86_64-pc-windows-msvc/release/darkfi-app.exe .

linux-release: linux
	cd release/linux && VERSION="$(VERSION)" ./make-appimage.sh
	mkdir -p $(BUILD_DIR)
	mv release/linux/darkfi_$(VERSION).zip $(BUILD_DIR)/darkfi-app_$(VERSION)_linux.zip
	mv release/linux/DarkFi-x86_64.AppImage $(BUILD_DIR)/darkfi-app_$(VERSION)_linux.AppImage

macos-release: macos
	cd release/macos && VERSION="$(VERSION)" ./make-app.sh
	mkdir -p $(BUILD_DIR)
	mv release/macos/darkfi_$(VERSION).zip $(BUILD_DIR)/darkfi-app_$(VERSION)_macosx.zip
	mv release/macos/darkfi.dmg $(BUILD_DIR)/darkfi-app_$(VERSION)_macosx.dmg

win64-release: win64-msvc
	cd release/win && VERSION="$(VERSION)" ./package.sh
	mkdir -p $(BUILD_DIR)
	mv release/win/darkfi_$(VERSION).zip $(BUILD_DIR)/darkfi-app_$(VERSION)_windows.zip
	mv release/win/darkfi-win64-$(VERSION)-installer.exe $(BUILD_DIR)/darkfi-app_$(VERSION)_windows.exe

android: $(SRC) $(PROOFS_BIN) fonts assets/forest_720x1280.mp4
	podman run -v $(shell pwd)/../../:/root/darkfi -w /root/darkfi/bin/app/ -t apk cargo quad-apk build --no-default-features --release $(RELEASE_FEATURES)
	-mv $(RELEASE_APK) darkfi-app.apk

android-release: android
	mkdir -p $(BUILD_DIR)
	cp darkfi-app.apk $(BUILD_DIR)/darkfi-app_$(VERSION)_android.apk

build-release: $(SRC) $(PROOFS_BIN) fonts assets/forest_1920x1080.ivf
	$(CARGO) build --no-default-features --release $(RELEASE_FEATURES)
	-mv target/release/darkfi-app .

# Download font data

fonts: data/font/ibm-plex-mono-regular.otf data/font/NotoColorEmoji.ttf data/font/darkfi-custom-emoji.ttf

data/font/ibm-plex-mono-regular.otf:
	mkdir -p data/font/
	wget -P data/font/ -c https://dark.fi/assets/ibm-plex-mono-regular.otf

data/font/NotoColorEmoji.ttf:
	mkdir -p data/font/
	wget -P data/font/ -c https://dark.fi/assets/NotoColorEmoji.ttf

data/font/darkfi-custom-emoji.ttf:
	mkdir -p data/font/
	wget -P data/font/ -c https://dark.fi/assets/darkfi-custom-emoji.ttf

# App data

data/forest_1920x1080.ivf:
	wget -P data/ -c https://dark.fi/assets/forest_1920x1080.ivf
assets/forest_1920x1080.ivf: data/forest_1920x1080.ivf
	rm -f assets/forest_720x1280.mp4
	cp data/forest_1920x1080.ivf assets/

data/forest_720x1280.mp4:
	wget -P data/ -c https://dark.fi/assets/forest_720x1280.mp4
assets/forest_720x1280.mp4: data/forest_720x1280.mp4
	rm -f assets/forest_1920x1080.ivf
	cp data/forest_720x1280.mp4 assets/

# zkas circuits (needed for darkirc plugin crate)

zkas:
	$(MAKE) -C ../../bin/zkas

$(PROOFS_BIN): zkas $(PROOFS_SRC)
	$(ZKAS) $(basename $@) -o $@

# Developer targets

compile-dev: $(SRC) $(PROOFS_BIN) fonts assets/forest_1920x1080.ivf
	$(CARGO) lbuild --release --no-default-features $(DEV_FEATURES)
	-mv target/release/darkfi-app .

dev:
	$(MAKE) compile-dev
	./darkfi-app 2>&1 | tee app.log

# Users should use the android-release and android-debug targets instead.
apk:
	$(MAKE) compile-apk
	$(MAKE) install-apk
	$(MAKE) log-apk

compile-apk: $(SRC) $(PROOFS_BIN) fonts assets/forest_720x1280.mp4
	cargo quad-apk build --no-default-features --release $(DEV_FEATURES)
	-mv $(RELEASE_APK) .

compile-release-apk: $(SRC) $(PROOFS_BIN) fonts assets/forest_720x1280.mp4
	cargo quad-apk build --no-default-features --release $(RELEASE_FEATURES)
	-mv $(RELEASE_APK) .

install-apk:
	-adb $(ADB_DEVICE_INST) uninstall darkfi.darkfi_app
	adb $(ADB_DEVICE_INST) install -r darkfi-app.apk

log-apk:
	reset
	adb $(ADB_DEVICE_LOG) logcat -c
	adb $(ADB_DEVICE_LOG) shell monkey -p darkfi.darkfi_app -c android.intent.category.LAUNCHER 1
	adb $(ADB_DEVICE_LOG) logcat -v color -s darkfi -s SAPP -s libc -s DEBUG -s ActivityManager -s ActivityTaskManager -s WindowManager -s AndroidRuntime -s rkfi.darkfi_app | tee output.log

# Useful for dev
podman-cli:
	podman run -v $(shell pwd)/../../:/root/darkfi -w /root/darkfi/bin/app/ -it apk bash

fmt:
	$(CARGO) +nightly fmt

clean:
	podman run -v $(shell pwd):/root/dw -w /root/dw -t apk rm -fr target/
	rm -f darkfi-app.apk

.PHONY: default build-release fonts zkas \
	macos linux win64-msvc linux-release macos-release win64-release \
	android android-release apk compile-apk compile-release-apk install-apk log-apk \
	compile-dev dev podman-cli fmt clean
