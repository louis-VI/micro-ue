param([switch]$SkipWasm)
$ErrorActionPreference='Stop'
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:HTTP_PROXY='';$env:HTTPS_PROXY='';$env:ALL_PROXY=''
if(-not $SkipWasm){
 cargo --config 'http.proxy=""' build -p micro-ue-wasm --release --target wasm32-unknown-unknown
 if($LASTEXITCODE){exit $LASTEXITCODE}
 wasm-bindgen target/wasm32-unknown-unknown/release/micro_ue_wasm.wasm --target web --out-dir web/public/wasm
 if($LASTEXITCODE){exit $LASTEXITCODE}
}
npm --prefix web run build
exit $LASTEXITCODE
