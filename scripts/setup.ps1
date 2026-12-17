$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
if (-not (Test-Path '.env')) {
    function New-Secret {
        $bytes = New-Object byte[] 32
        $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
        try { $rng.GetBytes($bytes) } finally { $rng.Dispose() }
        return ([BitConverter]::ToString($bytes)).Replace('-', '').ToLowerInvariant()
    }
    $config = Get-Content .env.example -Raw
    $config = $config.Replace('JWT_SECRET=CHANGE_ME_GENERATE_64_HEX_CHARACTERS', "JWT_SECRET=$(New-Secret)")
    $config = $config.Replace('ADMIN_SECRET=CHANGE_ME_GENERATE_64_HEX_CHARACTERS', "ADMIN_SECRET=$(New-Secret)")
    [System.IO.File]::WriteAllText((Join-Path (Get-Location).Path '.env'), $config, (New-Object System.Text.UTF8Encoding($false)))
    Write-Host 'Arquivo .env criado com chaves aleatorias.'
} else {
    Write-Host 'Arquivo .env existente preservado.'
}
docker compose up -d db
if ($LASTEXITCODE -ne 0) { throw 'Falha ao iniciar PostgreSQL.' }
docker compose ps
