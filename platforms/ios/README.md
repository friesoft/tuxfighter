# TuxFighter for iOS & iPadOS (Sideloading)

GitHub Actions builds a universal **unsigned `.ipa`** (`tuxfighter-<version>-ios-unsigned.ipa`) on `macos-latest` for **iPhone and iPad** (iOS 16+, Metal, ProMotion 120 Hz, unlocked orientations, iPad Split View/Stage Manager).

## Sideloading Options

Download the `.ipa` from a GitHub **Release** / **Snapshot Pre-Release** (or the `tuxfighter-ios` workflow artifact), then install it with your own free Apple ID using any standard sideloading tool:

- **AltStore / SideStore:** Import the `.ipa` in **My Apps** (+). Refreshes wirelessly over Wi-Fi / SideStore VPN every 7 days.
- **Sideloadly (macOS / Windows):** Connect your iPhone/iPad via USB, drag the `.ipa` into Sideloadly, enter your Apple ID, and click **Start**.
- **Developer Mode:** On iOS 16+, enable **Settings → Privacy & Security → Developer Mode**, and trust your Apple ID certificate under **Settings → General → VPN & Device Management**.

*(With a free Apple ID, sideloaded apps expire after 7 days unless refreshed. With a paid Apple Developer account, they last 1 year / can be uploaded to TestFlight.)*

## Local Build (macOS + Xcode)

```bash
rustup target add aarch64-apple-ios
brew install xcodegen

cargo build --release --target aarch64-apple-ios -p tuxfighter_ios
xcodegen generate --spec platforms/ios/project.yml
xcodebuild build \
  -project platforms/ios/TuxFighter.xcodeproj \
  -scheme TuxFighter \
  -configuration Release \
  -sdk iphoneos \
  -destination 'generic/platform=iOS' \
  CODE_SIGNING_ALLOWED=NO \
  CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY="" \
  DEVELOPMENT_TEAM="" \
  CONFIGURATION_BUILD_DIR="$PWD/build-ios"
```
