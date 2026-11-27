[CmdletBinding()]
param(
    [ValidateSet('partition', 'latency', 'loss', 'recovery')]
    [string]$Scenario = 'recovery',
    [ValidateRange(1, 3600)]
    [int]$DurationSeconds = 60,
    [string]$ApiUrl = 'http://127.0.0.1:8474',
    [string[]]$ProxyNames = @('edge-primary', 'edge-b', 'central-primary', 'nats-primary')
)

$ErrorActionPreference = 'Stop'

function Remove-Toxic([string]$ProxyName, [string]$ToxicName) {
    try {
        Invoke-RestMethod -Method Delete -Uri "$ApiUrl/proxies/$ProxyName/toxics/$ToxicName" | Out-Null
    }
    catch {
        if ($_.Exception.Response.StatusCode.value__ -ne 404) { throw }
    }
}

function Add-Toxic([string]$ProxyName, [object]$Body) {
    Invoke-RestMethod -Method Post -Uri "$ApiUrl/proxies/$ProxyName/toxics" -ContentType 'application/json' -Body ($Body | ConvertTo-Json -Depth 5) | Out-Null
}

function Ensure-Proxy([string]$ProxyName) {
    $listen = switch ($ProxyName) {
        'edge-primary' { '0.0.0.0:18081'; break }
        'edge-b' { '0.0.0.0:8083'; break }
        'central-primary' { '0.0.0.0:18080'; break }
        'nats-primary' { '0.0.0.0:14222'; break }
        default { throw "No disposable upstream mapping configured for proxy '$ProxyName'" }
    }
    $upstream = switch ($ProxyName) {
        'edge-primary' { 'edge:8081'; break }
        'edge-b' { 'edge-b:8081'; break }
        'central-primary' { 'central:8080'; break }
        'nats-primary' { 'nats:4222'; break }
    }

    $body = @{ name = $ProxyName; listen = $listen; upstream = $upstream; enabled = $true }
    try {
        Invoke-RestMethod -Method Post -Uri "$ApiUrl/proxies" -ContentType 'application/json' -Body ($body | ConvertTo-Json -Depth 5) | Out-Null
    }
    catch {
        $statusCode = $_.Exception.Response.StatusCode.value__
        if ($statusCode -ne 422 -and $statusCode -ne 409) { throw }
    }
}

foreach ($proxyName in $ProxyNames) {
    Ensure-Proxy $proxyName
}

foreach ($proxyName in $ProxyNames) {
    foreach ($toxicName in @('partition', 'latency', 'loss')) {
        Remove-Toxic $proxyName $toxicName
    }
}

if ($Scenario -eq 'recovery') {
    Write-Host "Recovery: removed partition, latency, and loss toxics at $(Get-Date -Format o)"
    exit 0
}

foreach ($proxyName in $ProxyNames) {
    switch ($Scenario) {
        'partition' {
            Add-Toxic $proxyName @{ name = 'partition'; type = 'timeout'; stream = 'downstream'; toxicity = 1.0; attributes = @{ timeout = 0 } }
        }
        'latency' {
            Add-Toxic $proxyName @{ name = 'latency'; type = 'latency'; stream = 'downstream'; toxicity = 1.0; attributes = @{ latency = 250; jitter = 50 } }
        }
        'loss' {
            Add-Toxic $proxyName @{ name = 'loss'; type = 'reset_peer'; stream = 'downstream'; toxicity = 1.0; attributes = @{ timeout = 0 } }
        }
    }
}

Write-Host "Applied '$Scenario' to $($ProxyNames -join ', ') at $(Get-Date -Format o) for $DurationSeconds seconds"
Write-Host 'Run the workload now. This script does not sleep so the terminal remains available for observation.'
Write-Host "Recover with: pwsh -NoProfile -File infrastructure/toxiproxy/scenarios.ps1 -Scenario recovery"
