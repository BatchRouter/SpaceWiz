# BuildWiz runs this before the install, after it and after the removal.
param([Parameter(Mandatory)] [string] $Moment)
if ($Moment -eq 'installed') {
    foreach ($command in 'spacewiz-scan', 'swz') {
        $scanner = Join-Path $env:LOCALAPPDATA "Programs\SpaceWiz\$command.exe"
        & python -B (Join-Path $env:APP_ROOT 'scripts/check-scanner.py') $scanner
        if ($LASTEXITCODE -ne 0) { throw "The installed $command did not count the files correctly." }
    }
}
