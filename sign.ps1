# Signs updates, so that installed copies take them. Run it like this, in this folder:
#   powershell -ExecutionPolicy Bypass -File sign.ps1 make           once: makes the key, and update.pub, its public half
#   powershell -ExecutionPolicy Bypass -File sign.ps1 backup E:\     puts a copy of the key on a USB stick. Keep that somewhere safe
#   powershell -ExecutionPolicy Bypass -File sign.ps1 restore E:\    brings it back, on a new PC
#   powershell -ExecutionPolicy Bypass -File sign.ps1 sign 0.4.2     after v0.4.2 is under Releases: writes update.txt for it
# Once update.txt is pushed, everybody gets that version. Not before.
# The key is in %APPDATA%\ChuckAndHollyKey, and only your Windows account can open it. It must never be in this folder or on GitHub.
param([Parameter(Mandatory)][ValidateSet('make', 'backup', 'restore', 'sign')][string]$Do, [string]$What)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Security, System.Core
$Home_ = if ($env:CH_KEYS) { $env:CH_KEYS } else { Join-Path $env:APPDATA 'ChuckAndHollyKey' }
$Key = Join-Path $Home_ 'update.key'
$Out = if ($env:CH_OUT) { $env:CH_OUT } else { $PSScriptRoot }
function Get-Hex([byte[]]$B) { -join ($B | ForEach-Object { $_.ToString('x2') }) }
function Get-Sha([byte[]]$B) { $H = [Security.Cryptography.SHA256]::Create(); try { , $H.ComputeHash($B) } finally { $H.Dispose() } }
function Save-Key([byte[]]$Raw) {
    if (Test-Path $Key) { throw "There's a key already, in $Key. Without it nobody gets updates any more, so it stays." }
    New-Item -ItemType Directory -Force $Home_ | Out-Null
    [IO.File]::WriteAllBytes($Key, [Security.Cryptography.ProtectedData]::Protect($Raw, $null, 'CurrentUser'))
}
function Read-Key { if (-not (Test-Path $Key)) { throw "There's no key in $Home_. Use make once, or restore." }; , [Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($Key), $null, 'CurrentUser') }
function Open-Key([byte[]]$Raw) { New-Object Security.Cryptography.ECDsaCng ([Security.Cryptography.CngKey]::Import($Raw, [Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)) }
function Get-Public([byte[]]$Raw) { Get-Hex $Raw[8..71] }
switch ($Do) {
    'make' {
        if (Test-Path $Key) { throw "There's a key already, in $Key. Without it nobody gets updates any more, so it stays." }
        # Without a name, so that Windows keeps no second copy of it.
        $P = New-Object Security.Cryptography.CngKeyCreationParameters
        $P.ExportPolicy = 'AllowPlaintextExport'
        $K = [Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::ECDsaP256, [NullString]::Value, $P)
        $Raw = $K.Export([Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)
        Save-Key $Raw
        [IO.File]::WriteAllText((Join-Path $Out 'update.pub'), (Get-Public $Raw) + "`n")
        "Made. The key is in $Key, and update.pub is its public half."
    }
    'backup' {
        if (-not $What -or -not (Test-Path $What -PathType Container)) { throw 'Where to? Like: sign.ps1 backup E:\' }
        $To = Join-Path $What 'Chuck-and-Holly-update-key.bin'
        if (Test-Path $To) { throw "$To is there already." }
        [IO.File]::WriteAllBytes($To, (Read-Key))
        "Copied to $To. Whoever has this file can send updates to everybody, so keep it like a house key."
    }
    'restore' {
        $Raw = [IO.File]::ReadAllBytes((Join-Path $What 'Chuck-and-Holly-update-key.bin'))
        if ((Get-Public $Raw) -ne ([IO.File]::ReadAllText((Join-Path $Out 'update.pub'))).Trim()) { throw "That's not the key that belongs to update.pub." }
        Save-Key $Raw
        'It is back.'
    }
    'sign' {
        if ($What -notmatch '^\d+\.\d+\.\d+$') { throw 'Which version? Like: sign.ps1 sign 0.4.2' }
        $Raw = Read-Key
        if ((Get-Public $Raw) -ne ([IO.File]::ReadAllText((Join-Path $Out 'update.pub'))).Trim()) { throw "Your key doesn't belong to update.pub." }
        # The one that people will get, and not one from this PC.
        $Exe = Join-Path ([IO.Path]::GetTempPath()) "Chuck-and-Holly-$What-$PID.exe"
        try {
            if ($env:CH_SETUP) { Copy-Item $env:CH_SETUP $Exe } else {
                [Net.ServicePointManager]::SecurityProtocol = 'Tls12'
                Invoke-WebRequest -UseBasicParsing "https://github.com/shitiz4553/chuck-and-holly/releases/download/v$What/Chuck-and-Holly-Setup.exe" -OutFile $Exe
            }
            $Is = (Get-Item $Exe).VersionInfo.FileVersion
            if ("$Is".Trim() -ne $What) { throw "That installer says it's version $Is, and not $What." }
            $B = [IO.File]::ReadAllBytes($Exe)
        } finally { Remove-Item $Exe -ErrorAction SilentlyContinue }
        $Sha = Get-Hex (Get-Sha $B)
        $Text = "Chuck and Holly update`nversion=$What`nsize=$($B.Length)`nsha256=$Sha`n"
        $Sig = Get-Hex ((Open-Key $Raw).SignHash((Get-Sha ([Text.Encoding]::ASCII.GetBytes($Text)))))
        [IO.File]::WriteAllText((Join-Path $Out 'update.txt'), "signature=$Sig`n$Text")
        "Signed $What, $($B.Length) bytes, $Sha. Push update.txt, and everybody gets it."
    }
}
