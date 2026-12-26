#Requires -Version 7.3
# Run from the checkout. Keep module locations in diagnostics but omit
# user-specific absolute paths from the distributed native code.
param(
    [Parameter(Mandatory)][string]$Target,
    [string]$Clang
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = Split-Path -Parent $PSScriptRoot
$linker = 'CARGO_TARGET_' + $Target.ToUpper().Replace('-','_') + '_LINKER'
$savedLinker = [Environment]::GetEnvironmentVariable($linker)
$savedFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $paths = @(
        "--remap-path-prefix=$HOME=/home/builder",
        "--remap-path-prefix=$cargoHome=/cargo",
        "--remap-path-prefix=$root=/src"
    )
    if ($Target.EndsWith('-android')) {
        if (-not $Clang) { throw 'Android NDK clang is required.' }
        [Environment]::SetEnvironmentVariable($linker, $Clang)
        $paths += @("-Clink-arg=--target=${Target}26", '-Clink-arg=-Wl,-z,max-page-size=16384')
        $kind = 'cdylib'
    } else {
        $kind = 'staticlib'
    }
    $env:CARGO_ENCODED_RUSTFLAGS = $paths -join [char]31
    cargo rustc --locked --release --lib --target $Target --crate-type $kind
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $savedFlags
    [Environment]::SetEnvironmentVariable($linker, $savedLinker)
}
