$exe = "D:\code_workspace\rustrover\ztool\gpui-tool\target\debug\gpui-tool.exe"
$dir = "D:\code_workspace\rustrover\ztool\gpui-tool"

Write-Host "Starting: $exe"
Start-Process -FilePath $exe -WorkingDirectory $dir
Start-Sleep -Seconds 3

$proc = Get-Process -Name "gpui-tool" -ErrorAction SilentlyContinue
if ($proc) {
    Write-Host "OK - Running (PID: $($proc.Id), Started: $($proc.StartTime))"
} else {
    Write-Host "FAIL - Process not found after 3s"
}
