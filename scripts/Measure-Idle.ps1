# Run with the desktop idle after building the release binary.
param([ValidateRange(15,3600)][int]$Seconds=60)
$ErrorActionPreference='Stop'
$exe = (Resolve-Path (Join-Path $PSScriptRoot '..\target\release\tamagachi.exe')).Path
if (Get-Process -Name tamagachi -ErrorAction SilentlyContinue) {
    throw 'Exit the current pet before measuring a fresh process.'
}
$pet = Start-Process -FilePath $exe -PassThru -WindowStyle Hidden
try {
    Start-Sleep -Seconds 3
    $pet.Refresh()
    if ($pet.HasExited) {throw 'The pet stopped before the measurement began.'}
    $start = $pet.TotalProcessorTime.TotalMilliseconds
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $samples = for ($i=0; $i -lt $Seconds; $i++) {
        Start-Sleep -Seconds 1
        $pet.Refresh()
        if ($pet.HasExited) {throw 'The pet exited during sampling.'}
        $pet.WorkingSet64
    }
    $cpuMs = $pet.TotalProcessorTime.TotalMilliseconds - $start
    $timer.Stop()
    $mem = $samples | Measure-Object -Average -Maximum
    [pscustomobject]@{
        Seconds = [Math]::Round($timer.Elapsed.TotalSeconds,2)
        CpuMilliseconds = $cpuMs
        CpuPercentOfOneCore = [Math]::Round(100*$cpuMs/$timer.Elapsed.TotalMilliseconds,4)
        WorkingSetMeanMiB = [Math]::Round($mem.Average/1MB,2)
        WorkingSetMaxMiB = [Math]::Round($mem.Maximum/1MB,2)
        PrivateMiBAtEnd = [Math]::Round($pet.PrivateMemorySize64/1MB,2)
        ExecutableBytes = (Get-Item $exe).Length
    }
} finally {
    if (!$pet.HasExited) {
        if (!$pet.CloseMainWindow() -or !$pet.WaitForExit(3000)) {
            Stop-Process -InputObject $pet
        }
    }
    $pet.Dispose()
}
