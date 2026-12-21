$ErrorActionPreference='Stop'
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:HTTP_PROXY='';$env:HTTPS_PROXY='';$env:ALL_PROXY=''
cargo fmt --check
if($LASTEXITCODE){exit $LASTEXITCODE}
cargo clippy --workspace --all-targets -- -D warnings
if($LASTEXITCODE){exit $LASTEXITCODE}
cargo test --workspace
if($LASTEXITCODE){exit $LASTEXITCODE}
& $PSScriptRoot/build.ps1
if($LASTEXITCODE){exit $LASTEXITCODE}
npm --prefix web test
if($LASTEXITCODE){exit $LASTEXITCODE}
npm --prefix web run test:e2e
if($LASTEXITCODE){exit $LASTEXITCODE}
& $PSScriptRoot/verify-static-export.ps1
exit $LASTEXITCODE
