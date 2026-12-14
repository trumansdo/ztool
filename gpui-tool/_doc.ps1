$env:STANDALONE_RUST_ROOT='D:\program_data\rust\1.99.1-x86_64-pc-windows-msvc'
$env:PATH="$env:STANDALONE_RUST_ROOT;$env:STANDALONE_RUST_ROOT\bin;$env:PATH"
Set-Location D:\code_workspace\rustrover\ztool\gpui-tool
& "$env:STANDALONE_RUST_ROOT\bin\cargo.exe" doc --no-deps -p gpui-kit -p gpui-component 2>&1 | Select-Object -Last 5
