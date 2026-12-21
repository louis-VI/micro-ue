$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$tempRoot=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$temp=Join-Path $tempRoot ("micro-ue-export-"+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $temp|Out-Null
$server=$null
try{
 Expand-Archive -LiteralPath (Join-Path $root 'web/artifacts/steel-breakout.zip') -DestinationPath $temp
 $server=Start-Process python -ArgumentList @('-m','http.server','4174','--bind','127.0.0.1','--directory',$temp) -WindowStyle Hidden -PassThru
 $ready=$false
 for($i=0;$i -lt 30;$i++){try{$response=Invoke-WebRequest 'http://127.0.0.1:4174' -UseBasicParsing -TimeoutSec 1;if($response.StatusCode -eq 200){$ready=$true;break}}catch{};Start-Sleep -Milliseconds 200}
 if(-not $ready){throw 'Independent static server did not start'}
 node (Join-Path $root 'scripts/verify-export.mjs')
 if($LASTEXITCODE){exit $LASTEXITCODE}
}finally{
 if($server -and -not $server.HasExited){Stop-Process -Id $server.Id}
 $resolved=[IO.Path]::GetFullPath($temp)
 if($resolved.StartsWith($tempRoot,[StringComparison]::OrdinalIgnoreCase) -and (Split-Path $resolved -Leaf).StartsWith('micro-ue-export-')){Remove-Item -LiteralPath $resolved -Recurse -Force -ErrorAction SilentlyContinue}
}
