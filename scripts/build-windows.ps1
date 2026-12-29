$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot/.."
cargo build --locked --release --offline -p red-hard-kiss-locker -p locker
if ($LASTEXITCODE) { throw "Cargo build failed" }
cargo test --release --offline --locked -p locker
if ($LASTEXITCODE) { throw "Core tests failed" }
New-Item -ItemType Directory -Force dist | Out-Null
Compress-Archive -Path target/release/rhk.exe,target/release/red-hard-kiss-locker.exe,LICENSE,crates/desktop/assets/LATO-LICENSE.txt,README.md,docs/DEPENDENCIES.md -DestinationPath dist/RED-HARD-KISS-LOCKER-windows-native.zip -Force
Get-FileHash -Algorithm SHA256 dist/RED-HARD-KISS-LOCKER-windows-native.zip
