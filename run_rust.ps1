$executables = @(
    "Searching_algorithm_Rust\linear_search\target\debug\linear_search.exe",
    "Searching_algorithm_Rust\binary_search\target\debug\binary_search.exe",
    "Searching_algorithm_Rust\jump_search\target\debug\jump_search.exe",
    "Searching_algorithm_Rust\interpolation_search\target\debug\interpolation_search.exe",
    "Searching_algorithm_Rust\exponential_search\target\debug\exponential_search.exe"
)

foreach ($exePath in $executables) {

    if (-Not (Test-Path $exePath)) {
        Write-Host "Error: Executable not found at $exePath"
        continue
    }

    Write-Host "Running: $exePath"

    # Initialize peak memory
    $peakMemMB = 0

    # Start the process
    $proc = Start-Process -FilePath $exePath -PassThru

    # Monitor memory while the process is running
    while (-not $proc.HasExited) {
        $proc.Refresh()
        $peakMemMB = [math]::Max($peakMemMB, $proc.WorkingSet64 / 1MB)
        Start-Sleep -Milliseconds 50
    }

    # Calculate execution time
    $time = $proc.ExitTime - $proc.StartTime

    Write-Host "================= Rust Profiling ================="
    Write-Host "Executable         : $exePath"
    Write-Host "Execution Time     : $($time.TotalSeconds) seconds"
    Write-Host "Peak Memory Usage  : $([math]::Round($peakMemMB,2)) MB"
    Write-Host "=================================================="
    Write-Host ""
}
