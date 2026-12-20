$ErrorActionPreference = "Stop"

if (-not (Get-Command wsl.exe -ErrorAction SilentlyContinue)) {
    throw "WSL was not found. Install or enable WSL before running this script."
}

$wslRepo = (& wsl.exe -e wslpath -a $PSScriptRoot)
if ($LASTEXITCODE -ne 0) {
    throw "Could not convert the repository path for WSL."
}

$quotedRepo = "'" + $wslRepo.Trim().Replace("'", "'\''") + "'"
$command = "cd $quotedRepo && exec cargo run"

& wsl.exe -e bash -lc $command
exit $LASTEXITCODE
