#Requires -Version 7.3
# Run after harmony.ps1, in an x64 VS Developer PowerShell on Windows.
# The SDK uses a Windows N-API module here, never a phone's ELF library.
param(
    [string]$Studio = 'C:\Program Files\Huawei\DevEco Studio',
    [switch]$HighDensity,
    [switch]$AllModes
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = Split-Path -Parent $PSScriptRoot
$project = "$root/platforms/harmony"
$run = "$root/build/bridge"
$bin = "$Studio/sdk/default/openharmony/previewer/common/bin"
$node = "$Studio/tools/node/node.exe"
$art = "$root/artifacts/preview-$([guid]::NewGuid())"
$oldPath = $env:Path
$oldJava = $env:JAVA_HOME
$oldSdk = $env:DEVECO_SDK_HOME
$children = @()
$pipes = @{}
$ratio = if ($HighDensity) { 2 } else { 1 }
$width = 780 * $ratio
$height = 1600 * $ratio
$delay = 105 * $ratio

function Stop-PreviewChild([Diagnostics.Process]$Process) {
    if ($Process -and !$Process.HasExited) {
        $Process.Kill($true)
        $Process.WaitForExit()
    }
}

function Build-PreviewPage {
    $argsList = @(
        ('"{0}/tools/hvigor/bin/hvigorw.js"' -f $Studio), '--mode', 'module',
        '-p', 'product=default', '-p', 'module=entry@default', '-p', 'buildMode=debug',
        '-p', 'buildRoot=.preview', '-p', 'previewMode=true',
        '-p', 'pagePath=src/main/ets/pages/Index.ets', 'PreviewBuild', '--no-daemon'
    )
    # PreviewBuild watches for edits after compiling. Keep this worker local
    # to the test and close only this process tree once output is available.
    $log = "$art/build.log"
    $task = Start-Process -WindowStyle Hidden -FilePath $node -ArgumentList $argsList -PassThru -WorkingDirectory $project -RedirectStandardOutput $log -RedirectStandardError "$log.err"
    try {
        $end = (Get-Date).AddMinutes(3)
        do {
            if (Select-String -Quiet 'BUILD SUCCESSFUL' $log) { return }
            if (Select-String -Quiet 'BUILD FAILED' $log,"$log.err") { break }
        } while (!$task.WaitForExit(400) -and (Get-Date) -lt $end)
        if (!(Select-String -Quiet 'BUILD SUCCESSFUL' $log)) { throw "Preview build failed. See $log" }
    } finally {
        Stop-PreviewChild $task
    }
}

function Send-PanelTap([int]$X, [int]$Y) {
    $pipe = $pipes['_commandPipe']
    foreach ($event in 'MousePress','MouseRelease') {
        $command = @{
            command = $event
            type = 'action'
            version = '1.0.1'
            args = @{ x = $X * $ratio; y = $Y * $ratio }
        }
        $bytes = [Text.Encoding]::UTF8.GetBytes(($command | ConvertTo-Json -Compress) + [char]0)
        $pipe.Write($bytes, 0, $bytes.Length)
        $pipe.Flush()
        Start-Sleep -Milliseconds $delay
    }
}

function Read-PreviewFrame {
    # Allow the producer to atomically replace this file even during a read.
    $share = [IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete
    $file = [IO.File]::Open("$art/display.jpg", 'Open', 'Read', $share)
    try {
        $bytes = [byte[]]::new($file.Length)
        $file.ReadExactly($bytes, 0, $bytes.Length)
        return ,$bytes
    } finally {
        $file.Dispose()
    }
}

function Save-PreviewFrame([string]$Name, [string]$Keys) {
    $before = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData((Read-PreviewFrame)))
    foreach ($key in ($Keys -split ' ')) {
        if (!$positions.ContainsKey($key)) { throw "Unknown key $key" }
        $point = $positions[$key]
        Send-PanelTap $point[0] $point[1]
    }
    Start-Sleep -Milliseconds (800 * $ratio)
    for ($i = 0; $i -lt 20; $i++) {
        if ($children[-1].HasExited) { throw "Preview reader exited. See $art/frames.err" }
        $bytes = Read-PreviewFrame
        $after = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
        if ($after -ne $before) { break }
        Start-Sleep -Milliseconds 100
    }
    [IO.File]::WriteAllBytes("$art/$Name.jpg", $bytes)
    if ($after -eq $before) { throw "No visible change for $Name" }
    Write-Output "$Name.jpg   $Keys"
}

try {
    New-Item -ItemType Directory -Path $art | Out-Null
    Write-Output $art
    if (!(Test-Path "$project/entry/src/main/resources/rawfile/NOTICE.txt")) {
        throw 'Run tools/harmony.ps1 first to prepare the project.'
    }
    & "$PSScriptRoot/bridge-test.ps1" -Studio $Studio -ForPreview
    $env:JAVA_HOME = "$Studio/jbr"
    $env:DEVECO_SDK_HOME = "$Studio/sdk"
    $env:Path = "$run;$bin;$Studio/tools/node;$Studio/tools/ohpm/bin;$env:JAVA_HOME/bin;$oldPath"
    Build-PreviewPage

    $pack = "$project/entry/.preview/default/intermediates"
    $res = "$pack/res/default"
    $socketName = "PocketCW$PID"
    $connect = @{}
    foreach ($suffix in '_commandPipe','_trace') {
        $pipe = [IO.Pipes.NamedPipeServerStream]::new(
            $socketName + $suffix, 'InOut', 1, 'Message', 'Asynchronous,CurrentUserOnly', 1048576, 16384)
        $pipes[$suffix] = $pipe
        $connect[$suffix] = $pipe.WaitForConnectionAsync()
    }
    $listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $port = $listener.LocalEndpoint.Port
    $listener.Stop()

    $options = @(
        '-j', ('"{0}/loader_out/default/ets"' -f $pack), '-n', 'PocketCW',
        '-or', $width, $height, '-cr', $width, $height,
        '-shape', 'rect', '-device', 'phone', '-url', 'pages/Index',
        '-refresh', 'full', '-card', 'false', '-bn', 'io.github.ann5t.pocketcw',
        '-cm', 'light', '-o', 'portrait', '-av', 'ACE_2_0', '-l', 'zh_CN',
        '-sd', (320 * $ratio), '-sm', 'dynamic', '-arp', ('"{0}"' -f $res),
        '-pm', 'Stage', '-pages', 'main_pages', '-cpm', 'false',
        '-ljPath', ('"{0}/loader/default/loader.json"' -f $pack),
        '-f', ('"{0}/module.json"' -f $res), '-ilt', 'true', '-s', $socketName,
        '-ts', "$($socketName)_trace", '-lws', $port
    )
    $children += Start-Process -WindowStyle Hidden -FilePath "$bin/Previewer.exe" -ArgumentList $options -WorkingDirectory $run -PassThru -RedirectStandardOutput "$art/preview.log" -RedirectStandardError "$art/preview.err"
    foreach ($key in $connect.Keys) {
        if (!$connect[$key].Wait(15000)) { throw "Previewer handshake failed ($key)" }
        $null = $pipes[$key].CopyToAsync([IO.Stream]::Null)
    }
    $reader = @(('"{0}/preview-frames.cjs"' -f $PSScriptRoot), $port, ('"{0}"' -f $art), $width, $height)
    $children += Start-Process -WindowStyle Hidden -FilePath $node -ArgumentList $reader -PassThru -RedirectStandardError "$art/frames.err"
    for ($i=0; $i -lt 150 -and !(Test-Path "$art/display.jpg"); $i++) { Start-Sleep -Milliseconds 100 }
    if (!(Test-Path "$art/display.jpg")) { throw 'No ArkUI frame received' }
    Start-Sleep -Milliseconds 1400
    # Baseline hit points are fixed independently of the running renderer.
    # @0 through @11 are direct taps on the application's home menu.
    $positions = @{
        '0' = 99,1515; '1' = 99,1388; '2' = 244,1388; '3' = 390,1388
        '4' = 99,1261; '5' = 244,1261; '6' = 390,1261; '7' = 99,1134
        '8' = 244,1134; '9' = 390,1134; 'ON' = 87,594; '⌂' = 208,594
        '▲' = 451,594; '︽' = 693,594; '☷' = 87,699; '↶' = 208,699
        '◀' = 329,699; 'OK' = 451,699; '▶' = 572,699; '︾' = 693,699
        '⇧' = 87,805; '变' = 208,805; 'f(x)' = 329,805; '▼' = 451,805
        '▤' = 572,805; '•••' = 693,805; '𝑥' = 87,911; '▤₋' = 208,911
        '√' = 329,911; '□ⁿ' = 451,911; '□²' = 572,911; 'logₐ' = 693,911
        '(−)' = 87,1017; 'sin' = 208,1017; 'cos' = 329,1017; 'tan' = 451,1017
        '(' = 572,1017; ')' = 693,1017; '⌫' = 536,1134; 'AC' = 681,1134
        '×' = 536,1261; '÷' = 681,1261; '+' = 536,1388; '−' = 681,1388
        '.' = 244,1515; '×10ⁿ' = 390,1515; '格式' = 536,1515; 'EXE' = 681,1515
        'skin' = 558,60; '@0' = 159,222; '@1' = 390,222; '@2' = 621,222
        '@3' = 159,397; '@4' = 390,397; '@5' = 621,397; '@6' = 159,222
        '@7' = 390,222; '@8' = 621,222; '@9' = 159,397; '@10' = 390,397
        '@11' = 621,397
    }
    # A changed frame proves the page responded. Check the JPEG readouts by eye.
    if ($AllModes) {
        foreach ($line in Get-Content "$root/tests/manual-keys.txt" -Encoding utf8) {
            if (!$line -or $line.StartsWith('#')) { continue }
            $keys, $expected, $case = $line.Split('|')
            Save-PreviewFrame "manual-$case" $keys
            Write-Output "    Expected: $expected"
        }
        $index = 0
        foreach ($line in Get-Content "$root/tests/preview.txt" -Encoding utf8) {
            if (!$line -or $line.StartsWith('#')) { continue }
            $keys, $expected = $line.Split('|')
            $index++
            Save-PreviewFrame ('{0:D2}' -f $index) $keys
            Write-Output "    Expected: $expected"
        }
    } else {
        Save-PreviewFrame 'precedence' '6 ÷ 2 ( 1 + 2 ) EXE'
        Save-PreviewFrame 'nested' 'AC ▤₋ 1 ▼ ▤₋ 2 ▼ 3 EXE'
        Save-PreviewFrame 'dark' 'skin'
        Save-PreviewFrame 'home' '⌂'
        Save-PreviewFrame 'root1' '▼ ▶ ▶ OK ▼ OK OK 1 EXE 2 EXE (−) 2 EXE EXE'
        Save-PreviewFrame 'root2' 'EXE'
        Write-Output 'Inspect 1, 3/2, dark 3/2, the home screen, -1+sqrt(3) and -1-sqrt(3).'
    }
} finally {
    foreach ($child in $children) { Stop-PreviewChild $child }
    foreach ($pipe in $pipes.Values) { $pipe.Dispose() }
    $env:Path = $oldPath
    $env:JAVA_HOME = $oldJava
    $env:DEVECO_SDK_HOME = $oldSdk
}
