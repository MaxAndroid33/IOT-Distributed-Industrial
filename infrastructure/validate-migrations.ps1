param(
    [switch]$SkipComposeStart
)

$ErrorActionPreference = "Stop"

if (-not $SkipComposeStart) {
    docker compose up -d postgres
}

for ($attempt = 1; $attempt -le 30; $attempt++) {
    docker compose exec -T postgres pg_isready -U industrial -d industrial_iot
    if ($LASTEXITCODE -eq 0) {
        break
    }
    if ($attempt -eq 30) {
        throw "PostgreSQL did not become ready in time."
    }
    Start-Sleep -Seconds 2
}

$roles = @(
    @{ Name = "central"; Database = "iot_migration_validation_central"; Directory = "central-server/migrations"; Test = "central_authorization_constraints.test.sql" }
    @{ Name = "edge"; Database = "iot_migration_validation_edge"; Directory = "edge-server/migrations"; Test = "edge_permission_command_constraints.test.sql" }
    @{ Name = "device"; Database = "iot_migration_validation_device"; Directory = "device-server/migrations"; Test = "device_identity_command_constraints.test.sql" }
)

foreach ($role in $roles) {
    $database = $role.Database

    docker compose exec -T postgres psql -U industrial -d postgres -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS $database;"
    docker compose exec -T postgres psql -U industrial -d postgres -v ON_ERROR_STOP=1 -c "CREATE DATABASE $database;"

    Get-ChildItem -Path $role.Directory -Filter "*.up.sql" | Sort-Object Name | ForEach-Object {
        Get-Content -Raw $_.FullName | docker compose exec -T postgres psql -U industrial -d $database -v ON_ERROR_STOP=1
        if ($LASTEXITCODE -ne 0) {
            throw "$($role.Name) up migration failed: $($_.Name)"
        }
    }

    $testFile = Join-Path $role.Directory $role.Test
    Get-Content -Raw $testFile | docker compose exec -T postgres psql -U industrial -d $database -v ON_ERROR_STOP=1
    if ($LASTEXITCODE -ne 0) {
        throw "$($role.Name) constraint test failed: $($role.Test)"
    }

    Get-ChildItem -Path $role.Directory -Filter "*.down.sql" | Sort-Object Name -Descending | ForEach-Object {
        Get-Content -Raw $_.FullName | docker compose exec -T postgres psql -U industrial -d $database -v ON_ERROR_STOP=1
        if ($LASTEXITCODE -ne 0) {
            throw "$($role.Name) down migration failed: $($_.Name)"
        }
    }

    docker compose exec -T postgres psql -U industrial -d postgres -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS $database;"
    Write-Host "Validated $($role.Name) migrations"
}
