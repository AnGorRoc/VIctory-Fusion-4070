# Custom Fused Launcher for Ryzen 7 7435HS (8C/16T) + RTX 4070 Laptop 8 GB + 16 GB RAM
# Combines:
# 1. trustno1-coder/VIctory-NVIDIA (foxhound base + Streamline DLSS + FrameGen + F1 menu + F3 panel)
# 2. Yaekai/victory-scarlett-3070 (VICTORY_TEXTURE_MIP_DROP, VICTORY_GPU_BACK_MAX_KB, VICTORY_NO_WATCHDOG, COPY_BESIDE, STORE_BESIDE)
# 3. TaynanGT/Vice-Tay 16GB Laptop Preset (VICTORY_WORKING_SET_MB, VICTORY_DSTORAGE_IO=direct, VICTORY_WINDOWS_BAR_MB, 8-core thread tuning)
# 4. Custom PC Controls (WASD + Shift + Space + F + F4 Mouse Look & Triggers)
param(
    # Defaults to game_dir in victory.toml (currently your G:\ dump) + game_scarlett_master.exe.
    [string]$Exe = '',
    [ValidateSet('diag', 'release')][string]$Build = 'release',
    [switch]$SeriesS = $true,
    [switch]$SeriesX,
    [ValidateSet('1440', '1080to1440', '4k')][string]$Res = '1080to1440',
    [ValidateSet('off', 'dlaa', 'quality', 'balanced', 'performance')][string]$Dlss = 'performance',
    [switch]$FrameGen,
    [ValidateRange(2, 6)][int]$FrameGenX = 2,
    [switch]$NoFrameGenReady = $true,
    [ValidateRange(0, 3)][int]$MipDrop = 1,
    [int]$WorkingSetMB = 4800,
    [ValidateRange(1, 1000)][int]$Fps = 1000,
    [hashtable]$More = @{}
)
if ($SeriesX) { $SeriesS = $false }
$repo = Split-Path $PSScriptRoot -Parent
if (-not $Exe) {
    # VICTORY_GAME_DIR (if set) takes precedence over victory.toml, same as the layer itself.
    $gameDir = $env:VICTORY_GAME_DIR
    if (-not $gameDir) {
        $tomlFile = Join-Path $repo 'victory.toml'
        if (Test-Path -LiteralPath $tomlFile) {
            foreach ($line in Get-Content -LiteralPath $tomlFile) {
                if ($line -match "^\s*game_dir\s*=\s*['""](.+?)['""]") { $gameDir = $Matches[1]; break }
            }
        }
    }
    if ($gameDir) { $Exe = Join-Path $gameDir 'game_scarlett_master.exe' }
}
if (-not $Exe) { Write-Host "No -Exe given, and no game_dir in victory.toml to default it from."; return }
$menuFile = Join-Path $repo 'victory-settings.txt'
$menu = [ordered]@{}
if (Test-Path -LiteralPath $menuFile) {
    foreach ($line in Get-Content -LiteralPath $menuFile) {
        if ($line -match '^\s*(VICTORY_[A-Z0-9_]+)\s*=(.*)$') { $menu[$Matches[1]] = $Matches[2].Trim() }
    }
}
$fpsWanted = $Fps
if ($menu.Contains('VICTORY_MENU_CONSOLE')) { $SeriesS = $menu['VICTORY_MENU_CONSOLE'] -eq 'series-s' }
if ($menu['VICTORY_MENU_RES'] -in '1440', '1080to1440', '4k') { $Res = $menu['VICTORY_MENU_RES'] }
if ($menu['VICTORY_MENU_DLSS'] -in 'off', 'dlaa', 'quality', 'balanced', 'performance') { $Dlss = $menu['VICTORY_MENU_DLSS'] }
if ($SeriesS -and $Dlss -eq 'dlaa') {
    Write-Host "Notice: Series S clamps DLAA to 'quality' (1280x720 -> 1920x1080 native Series S render target) to avoid title init crash." -ForegroundColor Yellow
    $Dlss = 'quality'
}
$timesWanted = $FrameGenX
if ($menu.Contains('VICTORY_MENU_FRAMEGEN')) {
    $FrameGen = $menu['VICTORY_MENU_FRAMEGEN'] -match '^[1-6]$'
    if ($menu['VICTORY_MENU_FRAMEGEN'] -match '^[2-6]$') { $timesWanted = [int]$menu['VICTORY_MENU_FRAMEGEN'] }
}
if ($menu['VICTORY_MENU_FPS'] -match '^\d+$' -and [int]$menu['VICTORY_MENU_FPS'] -ge 1 -and [int]$menu['VICTORY_MENU_FPS'] -le 1000) { $fpsWanted = [int]$menu['VICTORY_MENU_FPS'] }

$settings = @{
    # 1. Submission & Copy Machinery (Foxhound + Vice-Tay 8-core Ryzen 7 7435HS tuning + vc2 Indirect Merge & Port Constants)
    VICTORY_THIN = '1'; VICTORY_THIN_THREADS = '8'; VICTORY_UNDER_THREADS = '6'; VICTORY_LAND_THREADS = '4'
    # On 8-core Ryzen 7 7435HS, keep 3 pipeline workers at lowest priority with slow-pipeline gating
    # so shader compilation never steals CPU cores from command-list translation (VICTORY_THIN)
    VICTORY_PIPELINE_LOWEST = '1'; VICTORY_PIPELINE_WORKERS = '3'; VICTORY_MAP_THREADS = '1'
    VICTORY_JOIN_PARTS = '8'; VICTORY_RELAY = '2'; VICTORY_RELAY_COPY = '1'; VICTORY_WIDE_BACK = '1'
    # Avoid stalling the submission thread under the submission lock when the
    # dynamic descriptor pool is exhausted (PR #83); needs VICTORY_RELAY above.
    VICTORY_DYNAMIC_WAIT = '1'
    VICTORY_CARD_REHASH_RUNS = '1'; VICTORY_JOIN_COPIES = '1'; VICTORY_CARD_STEPS = '2'; VICTORY_CARD_AWAKE = '1'
    VICTORY_CARD_BUFFERS_MIN_KB = '64'; VICTORY_INDIRECT_WINDOW = '1'; VICTORY_INDIRECT_BATCH = '2'
    VICTORY_INDIRECT_MERGE = '1'; VICTORY_PORT_CONSTANTS = '1'
    VICTORY_UPLOAD_AHEAD = '1'; VICTORY_SHOW_AFTER = '1'; VICTORY_PLACED_ORDER = '1'

    # 2. 16 GB RAM & 8 GB VRAM Protection (Vice-Tay Laptop + Yaekai-3070 + VIctory-NVIDIA Memory Stack)
    VICTORY_WORKING_SET_MB = "$WorkingSetMB"
    # Memory stack (skornuta / VIctory-NVIDIA v2026.11.28): unused texture slots given back,
    # old allocators trimmed, small buffers packed, upload pool capped to 256 MB for 16 GB RAM
    VICTORY_SLOT_EVICT = '1'; VICTORY_ALLOCATOR_TRIM = '1'; VICTORY_BUDGET_PACK = '1'; VICTORY_UPLOAD_POOL_MB = '256'
    # Physical pages in 2 MiB sections instead of one giant section, so
    # Windows' large-page rebuild worker does not stall every map/unmap
    # while walking it (PR #44; measured on an 8 GB Ada mobile GPU).
    VICTORY_SECTION_MB = '2'
    # DirectStorage I/O mode: 'handles' for network/iSCSI storage (avoids unbuffered TCP/IP stalls)
    VICTORY_DSTORAGE_IO = 'handles'
    VICTORY_NO_WATCHDOG = '1'
    VICTORY_TEXTURE_MIP_DROP = "$MipDrop"
    VICTORY_GPU_BACK_MAX_KB = '512'
    VICTORY_INPLACE = '2'
    VICTORY_HEAP_PASS_ASIDE = '1'
    VICTORY_REFRESH_AHEAD = '1'; VICTORY_REFRESH_FRONT = '1'; VICTORY_ASK_EARLY = '1'
    VICTORY_COPY_BESIDE = '1'; VICTORY_STORE_BESIDE = '1'
    VICTORY_CARD_BUFFERS_MB = '768'; VICTORY_CARD_WINDOWS_MB = '768'
    VICTORY_CARD_ROOM_FOR_TARGETS_MB = '1280'; VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS = '3000'
    VICTORY_WINDOWS_BAR_MB = '2048'; VICTORY_WINDOW_KB = '64'; VICTORY_WINDOW_TAILS = '1'

    # 2b. PC Keyboard + Mouse Camera Compatibility (vc2)
    VICTORY_MOUSE_CAMERA = '1'; VICTORY_MOUSE_AUTO = '1'; VICTORY_MOUSE_SENS = '1.0'

    # 3. Shader writes into big write-combined copies stay on the card (-5 ms/frame)
    VICTORY_WC_NO_BACK = '1'; VICTORY_WC_NO_BACK_MIN_KB = '1024'
    VICTORY_SOFT_VIEWS = 'copies'

    # 4. Textures & Descriptor Heaps (GPU detiling + catchup streaming for vehicle movement)
    VICTORY_GPU_DETILE = '1'
    VICTORY_TEXTURE_POOL = '1'; VICTORY_RIPE_BLOCKS = '0'; VICTORY_TEXTURE_NO_WAIT = '1'; VICTORY_TEXTURE_CATCHUP = '1'
    VICTORY_TEXTURE_STAGE_MS = '16'; VICTORY_LEVELS_ON_DEMAND = '0'
    VICTORY_PRELUDE_UPLOADS = '1'; VICTORY_SHOW_NEW_LATER = '1'; VICTORY_POOL_SMALL = '0'; VICTORY_TABLED_REREAD = '1'
    VICTORY_QUEUE_HOST_TEXTURES = '0'
    VICTORY_HEAP_SYNC_FIRST = '1'; VICTORY_SYNC_IN_PLACE = '1'; VICTORY_SPANS_QUICK = '1'; VICTORY_SYNC_FINE = '1'
    VICTORY_HEAP_SYNC_AT_SUBMIT = '1'

    # 5. Lighting, Early Depth, and Skipped Passes (Decal defrag + Heat-haze + Water Tiled Volumetrics + Dead RT passes)
    VICTORY_AMBIENT = '1.0'; VICTORY_AMBIENT_AIR = '1.5'; VICTORY_AMBIENT_SPECULAR = '1'
    VICTORY_EARLY_DEPTH = '1'
    VICTORY_WATER_LIGHT = '0'
    VICTORY_BVH_NO_HIT = '1'; VICTORY_RT_SKIP_DEAD = '1'
    VICTORY_LEAVE_OUT = '02384a60fda6f2d0,731a39171b568298'
    VICTORY_PIPELINE_BOOK = '1'
    VICTORY_D3D12_DRED = '0'
}

if (-not $SeriesS) {
    if ($Res -eq '1440') { $settings.VICTORY_NATIVE_1440P = '1' }
    elseif ($Res -eq '1080to1440') { $settings.VICTORY_RENDER_1080P = '1' }
}
if ($Dlss -ne 'off') {
    $sl = if ($env:VICTORY_STREAMLINE_DIR) { $env:VICTORY_STREAMLINE_DIR } else { Join-Path $repo 'nvidia-sdk\Streamline\bin\x64' }
    if (Test-Path (Join-Path $sl 'sl.interposer.dll')) {
        $settings.VICTORY_DLSS = '1'; $settings.VICTORY_DLSS_MODE = $Dlss; $settings.VICTORY_STREAMLINE_DIR = $sl
        if ($FrameGen) { $settings.VICTORY_FRAMEGEN = '1'; $settings.VICTORY_FRAMEGEN_X = [string]$timesWanted }
        elseif (-not $NoFrameGenReady) { $settings.VICTORY_FRAMEGEN = '1'; $settings.VICTORY_FRAMEGEN_X = '0' }
        # On an 8 GB RTX 4070 Laptop, keep texture room at 78% when FrameGen is active, 84% otherwise
        if ($settings.VICTORY_FRAMEGEN -eq '1') { $settings.VICTORY_TEXTURE_ROOM_PERCENT = if ($FrameGen) { '78' } else { '84' } }
    }
}
if ($fpsWanted -ge 1000) {
    # No wait of ours, and the title told 59 (not its "no limit", which halves a per-frame scale of its own):
    # real game simulation speed from 15 to 59 rendered frames a second.
    $settings.VICTORY_FRAME_INTERVAL_MS = '0'; $settings.VICTORY_TITLE_FPS = '59'
}
elseif ($fpsWanted -gt 0) {
    $settings.VICTORY_FRAME_INTERVAL_MS = ([math]::Round(1000 / $fpsWanted, 3)).ToString([Globalization.CultureInfo]::InvariantCulture)
}
foreach ($k in $menu.Keys) {
    if ($k -like 'VICTORY_MENU_*') { continue }
    if ($menu[$k]) { $settings[$k] = $menu[$k] } else { $settings.Remove($k) }
}
foreach ($k in $More.Keys) { $settings[$k] = $More[$k] }
$console = if ($SeriesS) { 'series-s' } else { 'series-x' }
$settings.VICTORY_MENU_CONSOLE = $console
$settings.VICTORY_MENU_RES = $Res
$settings.VICTORY_MENU_DLSS = if ($settings.VICTORY_DLSS -eq '1') { $Dlss } else { 'off' }
$settings.VICTORY_MENU_FRAMEGEN = if ($settings.VICTORY_FRAMEGEN -eq '1') { [string]$settings.VICTORY_FRAMEGEN_X } else { '0' }
$settings.VICTORY_MENU_FPS = [string]$fpsWanted
$settings.VICTORY_MENU_FILE = $menuFile
$settings.VICTORY_MENU_PLAY = $MyInvocation.MyCommand.Path
$settings.VICTORY_MENU_ARGS = "-Exe '$($Exe -replace "'", "''")' -Build $Build$(if ($NoFrameGenReady) { ' -NoFrameGenReady' })"

$victory = Join-Path $repo "target\$Build\victory.exe"
if (-not (Test-Path -LiteralPath $Exe)) { Write-Host "No $Exe."; return }
$paths = 'VICTORY_CONFIG', 'VICTORY_GAME_DIR', 'VICTORY_CACHE_DIR', 'VICTORY_DATA_DIR', 'VICTORY_STREAMLINE_DIR'
Get-ChildItem Env:VICTORY_* -ErrorAction SilentlyContinue | Where-Object { $_.Name -notin $paths } | ForEach-Object { Remove-Item "Env:$($_.Name)" }
foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }

$logs = 'D:\gta\Victory-Fusion-4070-storage\logs'
New-Item -ItemType Directory -Force $logs | Out-Null
$log = Join-Path $logs ('fusion-4070-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date))
$writer = [IO.StreamWriter]::new($log, $false, [Text.UTF8Encoding]::new($false)); $writer.AutoFlush = $true
$writer.WriteLine("# console=$console build=$Build switches: " + (($settings.GetEnumerator() | Sort-Object Name | ForEach-Object { "$($_.Name)=$($_.Value)" }) -join ' '))
Write-Host "Log: $log"
Push-Location $repo
try { & $victory run $Exe --console $console --execute 2>&1 | ForEach-Object { $line = "$_"; $writer.WriteLine($line); $line } }
finally { Pop-Location; $writer.Dispose() }
