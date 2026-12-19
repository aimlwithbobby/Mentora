$ErrorActionPreference = 'Stop'
if(Test-Path 'D:\LocalRAG-Dev\cargo\bin\cargo.exe'){
    $env:CARGO_HOME='D:\LocalRAG-Dev\cargo'
    $env:RUSTUP_HOME='D:\LocalRAG-Dev\rustup'
    $env:Path="$env:CARGO_HOME\bin;$env:Path"
}
$env:CARGO_BUILD_JOBS='1'
