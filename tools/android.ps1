#Requires -Version 7.3
param(
    [string]$Sdk = $env:ANDROID_HOME,
    [string]$Ndk = $env:ANDROID_NDK_HOME,
    [string]$BuildTools = '35.0.0',
    [int]$VersionCode = 20003,
    [string]$SigningDirectory = (Join-Path $env:LOCALAPPDATA 'Pocket-CW\signing')
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
if (-not $IsWindows) { throw 'This packaging script uses Windows DPAPI for the local key store.' }
if (-not $Sdk) { throw 'Set ANDROID_HOME to the Android SDK path.' }
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
$oldPath = $env:Path
try {
    if ($env:JAVA_HOME) { $env:Path = "$env:JAVA_HOME\bin;$env:Path" }
    $tools = Join-Path $Sdk "build-tools\$BuildTools"
    $platform = Join-Path $Sdk 'platforms\android-35\android.jar'
    if (-not (Test-Path -LiteralPath $platform)) { throw 'Android platform 35 missing.' }
    $version = (Select-String -LiteralPath Cargo.toml -Pattern '^version = "(.+)"$').Matches.Groups[1].Value
    $llvm = Join-Path $Ndk 'toolchains/llvm/prebuilt/windows-x86_64/bin'
    if (-not (Test-Path -LiteralPath "$llvm/clang.exe")) { throw 'Set ANDROID_NDK_HOME to the Android NDK path.' }
    $out = Join-Path $root "dist\Pocket-CW-$version.apk"
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    $work = Join-Path $root ('build\android-' + [guid]::NewGuid())
    New-Item -ItemType Directory -Force -Path "$work\classes", "$work\assets", "$work\res\drawable-nodpi" | Out-Null
    Copy-Item -LiteralPath assets/icon.png -Destination "$work\res\drawable-nodpi\icon.png"
    Copy-Item -LiteralPath assets/NOTICE.txt -Destination "$work/assets/NOTICE.txt"
    foreach ($spec in @(@('aarch64-linux-android','arm64-v8a'), @('x86_64-linux-android','x86_64'))) {
        $target, $abi = $spec
        & "$PSScriptRoot/native.ps1" -Target $target -Clang "$llvm/clang.exe"
        New-Item -ItemType Directory -Force -Path "$work/lib/$abi" | Out-Null
        Copy-Item -LiteralPath "target/$target/release/libpocketcw.so" -Destination "$work/lib/$abi/libpocketcw.so"
    }
    & "$tools\aapt2.exe" compile --dir "$work\res" -o "$work\res.zip"
    & "$tools\aapt2.exe" link -I $platform --manifest platforms/android/AndroidManifest.xml -A "$work\assets" --version-code $VersionCode --version-name $version -o "$work\base.apk" "$work\res.zip"
    javac --release 17 -encoding UTF-8 -classpath $platform -d "$work\classes" platforms/android/CalculatorActivity.java
    jar cf "$work\classes.jar" -C "$work\classes" .
    & "$tools\d8.bat" --min-api 26 --lib $platform --output $work "$work\classes.jar"
    jar uf "$work\base.apk" -C $work classes.dex -C $work lib
    & "$tools\zipalign.exe" -P 16 -f 4 "$work\base.apk" "$work\aligned.apk"

    # Per-user preview identity, never shared with another project or included in the APK.
    $SigningDirectory = [IO.Path]::GetFullPath($SigningDirectory)
    if ($SigningDirectory.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { throw 'Keep the signing key outside the checkout.' }
    New-Item -ItemType Directory -Force -Path $SigningDirectory | Out-Null
    $store = Join-Path $SigningDirectory 'pocket-cw-preview.p12'
    $protected = Join-Path $SigningDirectory 'pocket-cw-preview.dpapi'
    if (!(Test-Path -LiteralPath $protected) -and !(Test-Path -LiteralPath $store)) {
        $password = [Convert]::ToBase64String([Security.Cryptography.RandomNumberGenerator]::GetBytes(36))
        ConvertTo-SecureString -String $password -AsPlainText -Force | ConvertFrom-SecureString | Set-Content -LiteralPath $protected -Encoding ascii
    }
    $secret = Get-Content -LiteralPath $protected | ConvertTo-SecureString
    $env:POCKET_CW_SIGN = [Net.NetworkCredential]::new('', $secret).Password
    if (!(Test-Path -LiteralPath $store)) {
        keytool -genkeypair -storetype PKCS12 -keystore $store -alias pocket-cw-preview -storepass:env POCKET_CW_SIGN -keyalg RSA -keysize 3072 -validity 10950 -dname 'CN=Pocket CW Preview'
    }
    & "$tools\apksigner.bat" sign --ks $store --ks-pass env:POCKET_CW_SIGN --ks-key-alias pocket-cw-preview --v4-signing-enabled false --out $out "$work\aligned.apk"
    & "$tools\apksigner.bat" verify --verbose --print-certs $out
    & "$tools\zipalign.exe" -c -P 16 4 $out
    & "$tools\aapt2.exe" dump badging $out | Select-String -Pattern '^package:|^minSdkVersion:|^targetSdkVersion:|^application-label:|^uses-permission:|^application-debuggable|^launchable-activity:|^native-code:'
    Get-FileHash -Algorithm SHA256 -LiteralPath $out
} finally {
    $env:POCKET_CW_SIGN = $null
    $env:Path = $oldPath
    Pop-Location
}
