#Requires -Version 7.3
param([string]$Studio = 'C:\Program Files\Huawei\DevEco Studio')
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
$oldPath = $env:Path
$oldJava = $env:JAVA_HOME
$oldSdk = $env:DEVECO_SDK_HOME
try {
    $env:DEVECO_SDK_HOME = "$Studio\sdk"
    $env:JAVA_HOME = "$Studio\jbr"
    $env:Path = "$Studio\tools\node;$Studio\tools\ohpm\bin;$Studio\tools\hvigor\bin;$env:JAVA_HOME\bin;$env:Path"
    $native = "$Studio\sdk\default\openharmony\native"
    $version = (Select-String -LiteralPath Cargo.toml -Pattern '^version = "(.+)"$').Matches.Groups[1].Value
    $app = (Get-Content platforms/harmony/AppScope/app.json5 -Raw | ConvertFrom-Json).app
    if ($version -ne $app.versionName) { throw 'Update AppScope/app.json5 to the same version as Cargo.toml.' }
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    $ohEntry="platforms/harmony/entry"
    $clang="$native/llvm/bin/clang.exe"
    foreach($spec in @(@("aarch64","arm64-v8a"),@("x86_64","x86_64"))){
        $arch,$abi=$spec
        $outdir="$ohEntry/libs/$abi"
        $target="$arch-unknown-linux-ohos"
        & "$PSScriptRoot/native.ps1" -Target $target
        New-Item -ItemType Directory -Force -Path $outdir | Out-Null
        & $clang "--target=$arch-linux-ohos" "--sysroot=$native/sysroot" -std=c17 -O2 -fPIC -shared -s -fvisibility=hidden -Wall -Wextra -Werror '-Wl,-z,max-page-size=16384' '-Wl,-soname,libpocketcw.so' '-Wl,--exclude-libs,ALL' '-Wl,--gc-sections' '-Wl,--no-undefined' -o "$outdir/libpocketcw.so" "$ohEntry/src/main/cpp/adapter.c" "target/$target/release/libpocketcw.a" '-lace_napi.z' -lm -ldl
        if ($LASTEXITCODE) {throw "Linking failed for $abi"}
        & "$native/llvm/bin/llvm-readelf.exe" -d "$outdir/libpocketcw.so" | Select-String "NEEDED|SONAME"
    }
    foreach ($base in @("platforms/harmony/entry/src/main", "platforms/harmony/AppScope")) {
        $dir = "$base/resources/base/media"
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        Copy-Item -LiteralPath assets/icon.png -Destination "$dir/icon.png"
    }
    $raw = "platforms/harmony/entry/src/main/resources/rawfile"
    New-Item -ItemType Directory -Force -Path $raw | Out-Null
    Copy-Item -LiteralPath assets/NOTICE.txt -Destination "$raw/NOTICE.txt"

    Set-Location platforms/harmony
    ohpm install
    hvigorw --mode module -p product=default -p module=entry@default -p buildMode=release assembleHap --no-daemon
    $hap = 'entry/build/default/outputs/default/entry-default-unsigned.hap'
    $out = "$root/dist/Pocket-CW-$version-unsigned.hap"
    Copy-Item -LiteralPath $hap -Destination $out
    Get-FileHash -Algorithm SHA256 -LiteralPath $out
} finally {
    $env:Path = $oldPath
    $env:JAVA_HOME = $oldJava
    $env:DEVECO_SDK_HOME = $oldSdk
    Pop-Location
}
