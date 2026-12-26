#Requires -Version 7.3
# For an x64 Visual Studio Developer PowerShell with Node and Rust in PATH.
# This runs the same adapter against Node's N-API 1 implementation on Windows.
param(
    [string]$Studio = 'C:\Program Files\Huawei\DevEco Studio',
    [switch]$ForPreview
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $native = "$Studio\sdk\default\openharmony\native"
    cargo rustc --locked --lib --features bridge-test --crate-type cdylib
    $out = 'build/bridge'
    $headers="$native/sysroot/usr/include"
    New-Item -Path "$out/inc/info" -Force -ItemType Directory | Out-Null
    foreach ($file in @("node_api.h", "node_api_types.h", "js_native_api.h", "js_native_api_types.h", "info/application_target_sdk_version.h")) {
       Copy-Item -LiteralPath "$headers/$file" -Destination "$out/inc/$file"
    }
    $src = 'platforms/harmony/entry/src/main/cpp/adapter.c'
    $imports = [regex]::Matches((Get-Content -LiteralPath $src -Raw), '(napi_\w+)\(') | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique
    $hostDll = if ($ForPreview) { 'libace_napi.dll' } else { 'node.exe' }
    $module = if ($ForPreview) { 'module/libpocketcw.dll' } else { 'adapter.node' }
    if ($ForPreview) {
        $bin = "$Studio/sdk/default/openharmony/previewer/common/bin"
        Copy-Item -LiteralPath "$bin/module" -Destination $out -Recurse -Force
    }
    @("LIBRARY $hostDll", "EXPORTS") + $imports | Set-Content -Encoding ASCII "$out/napi.def"
    lib.exe /nologo /machine:x64 "/def:$out/napi.def" "/out:$out/napi.lib"
    Copy-Item -LiteralPath target/debug/pocketcw.dll -Destination "$out/pocketcw.dll"
    cl.exe /nologo /W3 /std:c17 /utf-8 /DBUILDING_NODE_EXTENSION /DNAPI_VERSION=1 /MD /LD "/I$out/inc" "/Fo$out/adapter.obj" $src "$out/napi.lib" target/debug/pocketcw.dll.lib /link "/out:$out/$module" "/implib:$out/adapter.lib"
    if (!$ForPreview) { node tools/bridge-test.cjs }
} finally {
    Pop-Location
}
