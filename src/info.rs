//! System information collection for Linux (including WSL) and macOS.

use std::env;

#[cfg(target_os = "linux")]
use crate::util::read_file;
use crate::util::{cmd_output, read_trim};

#[derive(Debug, Clone)]
pub struct MemInfo {
    pub total: u64,
    pub available: Option<u64>,
    /// Memory ceiling usable from inside WSL (the VM's assigned RAM).
    pub usable: Option<u64>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Vram {
    /// Both used and total VRAM are known.
    UsedTotal {
        used: u64,
        total: u64,
    },
    /// Only total VRAM is known (usage is not exposed).
    TotalOnly {
        total: u64,
    },
    /// Integrated GPU that shares system RAM.
    Shared,
    /// Apple silicon unified memory.
    Unified,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Gpu {
    pub name: String,
    pub vram: Vram,
    pub driver: Option<String>,
    pub temperature_c: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub model: String,
    pub cores: Option<u64>,
    pub threads: Option<u64>,
    pub temperature_c: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct WslInfo {
    pub version: Option<String>,
    pub wslg_version: Option<String>,
    pub distro: String,
    /// WSL generation of this distro: `1` or `2`.
    pub generation: u8,
}

#[derive(Debug, Clone)]
pub struct BatteryInfo {
    pub percent: f64,
    pub state: String,
    pub time_remaining_secs: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct DiskInfo {
    /// Display label: `/`, a Windows drive (`C:`) or a mount point.
    pub name: String,
    /// Disk type: `NVMe`, `SSD`, `HDD`, `eMMC`, `USB`, `SCM`, `Virtual`, `Windows`, `LVM`, `Disk`.
    pub kind: String,
    pub total: u64,
    pub used: u64,
    pub temperature_c: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub user: String,
    pub hostname: String,
    /// Host operating system name/edition (Windows in WSL, Linux distro, macOS).
    pub os_edition: String,
    /// Host operating system version.
    pub os_version: Option<String>,
    /// Linux distribution ID (also used for logo selection inside WSL).
    pub os_id: String,
    pub os_like: Vec<String>,
    pub wsl: Option<WslInfo>,
    pub cpu: CpuInfo,
    pub ram: Option<MemInfo>,
    pub gpus: Vec<Gpu>,
    pub kernel: String,
    pub uptime_secs: Option<u64>,
    pub load5: Option<f64>,
    pub shell: String,
    pub battery: Option<BatteryInfo>,
    pub disks: Vec<DiskInfo>,
}

/// Collect all available information. Missing values fall back to `Unknown`
/// (or `None` for optional entries) instead of failing the whole run.
pub fn collect(temperatures: bool) -> SystemInfo {
    let _ = temperatures;
    let mut info = SystemInfo {
        user: env::var("USER")
            .or_else(|_| env::var("LOGNAME"))
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "user".to_string()),
        hostname: hostname(),
        os_edition: "Unknown".to_string(),
        os_version: None,
        os_id: String::new(),
        os_like: Vec::new(),
        wsl: None,
        cpu: CpuInfo {
            model: "Unknown".to_string(),
            cores: None,
            threads: None,
            temperature_c: None,
        },
        ram: None,
        gpus: Vec::new(),
        kernel: "Unknown".to_string(),
        uptime_secs: None,
        load5: None,
        shell: shell_info(),
        battery: None,
        disks: Vec::new(),
    };

    #[cfg(target_os = "linux")]
    collect_linux(&mut info, temperatures);

    #[cfg(target_os = "macos")]
    collect_macos(&mut info);

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    collect_other(&mut info);

    info
}

fn hostname() -> String {
    read_trim("/proc/sys/kernel/hostname")
        .or_else(|| cmd_output("hostname", &[]))
        .unwrap_or_else(|| "localhost".to_string())
}

fn shell_info() -> String {
    let Some(shell_path) = env::var("SHELL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    else {
        return "Unknown".to_string();
    };

    let name = std::path::Path::new(&shell_path)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or(&shell_path)
        .to_string();

    match shell_version(&shell_path) {
        Some(version) => format!("{name} {version}"),
        None => name,
    }
}

fn shell_version(shell: &str) -> Option<String> {
    let out = cmd_output(shell, &["--version"])?;
    let line = out.lines().next()?.trim();
    if line.is_empty() {
        return None;
    }

    if let Some(idx) = find_ascii_case_insensitive(line, "version ") {
        let rest = &line[idx + "version ".len()..];
        let token = rest
            .split(|c: char| c.is_whitespace() || c == ',')
            .next()
            .unwrap_or("")
            .trim();
        let token = token.trim_end_matches(|c: char| {
            !(c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
        });
        let short = token.split('(').next().unwrap_or(token);
        if short.chars().any(|c| c.is_ascii_digit()) {
            return Some(short.to_string());
        }
    }

    // Formats such as "zsh 5.9 (x86_64-...)" or a bare "0.99.1".
    for token in line.split_whitespace() {
        let token = token.trim_end_matches(|c: char| c == ',' || c == ')');
        let Some(first) = token.chars().next() else {
            continue;
        };
        if first.is_ascii_digit()
            && token.contains('.')
            && token
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
        {
            return Some(token.to_string());
        }
    }
    None
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&i| h[i..i + n.len()].eq_ignore_ascii_case(n))
}

// ---------------------------------------------------------------------------
// Linux / WSL
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
struct LinuxDistro {
    id: String,
    id_like: Vec<String>,
    name: String,
    version_id: Option<String>,
    version: Option<String>,
    pretty_name: String,
}

#[cfg(target_os = "linux")]
impl LinuxDistro {
    fn load() -> Self {
        let content = read_file("/etc/os-release")
            .or_else(|| read_file("/usr/lib/os-release"))
            .unwrap_or_default();
        let field = |key: &str| os_release_field(&content, key).filter(|value| !value.is_empty());
        LinuxDistro {
            id: field("ID").unwrap_or_default().to_lowercase(),
            id_like: field("ID_LIKE")
                .map(|value| {
                    value
                        .split_whitespace()
                        .map(|token| token.to_lowercase())
                        .collect()
                })
                .unwrap_or_default(),
            name: field("NAME").unwrap_or_default(),
            version_id: field("VERSION_ID"),
            version: field("VERSION"),
            pretty_name: field("PRETTY_NAME").unwrap_or_default(),
        }
    }

    fn display_name(&self) -> String {
        if !self.pretty_name.is_empty() {
            return self.pretty_name.clone();
        }
        if self.name.is_empty() {
            return "Linux".to_string();
        }
        match &self.version {
            Some(version) => format!("{} {version}", self.name),
            None => self.name.clone(),
        }
    }

    fn edition(&self) -> String {
        if !self.name.is_empty() {
            self.name.clone()
        } else {
            self.display_name()
        }
    }

    fn version(&self) -> Option<String> {
        if self.name.is_empty() {
            return None;
        }
        self.version_id
            .clone()
            .or_else(|| self.version.clone())
            .filter(|value| !value.is_empty())
    }
}

#[cfg(target_os = "linux")]
fn collect_linux(info: &mut SystemInfo, temperatures: bool) {
    let distro = LinuxDistro::load();
    info.os_id = if distro.id.is_empty() {
        "linux".to_string()
    } else {
        distro.id.clone()
    };
    info.os_like = distro.id_like.clone();

    let kernel = read_trim("/proc/sys/kernel/osrelease")
        .or_else(|| cmd_output("uname", &["-r"]))
        .unwrap_or_else(|| "Unknown".to_string());
    info.kernel = kernel.clone();
    let kernel_lower = kernel.to_lowercase();

    let wsl_detected = is_wsl(&kernel_lower);
    let mut host_ram = None;
    let mut host_temps = None;
    let mut host_disk_types: Vec<(String, String)> = Vec::new();
    if wsl_detected {
        let cli = wsl_cli_info();
        let WindowsHostInfo {
            edition,
            version,
            ram,
            battery,
            disk_types,
        } = windows_host_info();
        if temperatures {
            host_temps = Some(windows_temperatures());
        }
        info.os_edition = edition.unwrap_or_else(|| "Windows".to_string());
        info.os_version = cli.windows_version.or(version);
        let wsl_version = cli
            .wsl_version
            .or_else(|| Some(detect_wsl_generation(&kernel_lower).to_string()));
        info.wsl = Some(WslInfo {
            version: wsl_version,
            wslg_version: cli.wslg_version,
            distro: distro.display_name(),
            generation: detect_wsl_generation(&kernel_lower),
        });
        info.battery = battery;
        host_ram = ram;
        host_disk_types = disk_types;
    } else {
        info.os_edition = distro.edition();
        info.os_version = distro.version();
        info.battery = battery_linux();
    }

    info.cpu = cpu_linux(temperatures);
    if let Some(host) = host_temps.as_ref() {
        if info.cpu.temperature_c.is_none() {
            info.cpu.temperature_c = select_host_cpu_temperature(&host.cpu);
        }
    }
    let guest_ram = ram_linux();
    if let Some(host) = host_ram.as_mut() {
        if let Some(guest) = guest_ram.as_ref() {
            host.usable = Some(guest.total.min(host.total));
        }
    }
    info.ram = host_ram.or(guest_ram);
    info.gpus = gpus_linux(wsl_detected);
    if let Some(host) = host_temps.as_ref() {
        apply_host_gpu_temperatures(&mut info.gpus, host);
    }
    info.uptime_secs = uptime_linux();
    info.load5 = loadavg_linux();
    info.disks = disks_linux(temperatures);
    apply_windows_disk_types(&mut info.disks, &host_disk_types);
    if let Some(host) = host_temps.as_ref() {
        apply_host_disk_temperatures(&mut info.disks, host);
    }
}

#[cfg(target_os = "linux")]
fn os_release_field(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((field, value)) = line.split_once('=') else {
            continue;
        };
        if field.trim() != key {
            continue;
        }
        let value = value.trim();
        let quoted = value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')));
        if quoted {
            let inner = &value[1..value.len() - 1];
            return Some(if value.starts_with('"') {
                unescape(inner)
            } else {
                inner.to_string()
            });
        }
        return Some(value.to_string());
    }
    None
}

#[cfg(target_os = "linux")]
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
            } else {
                out.push('\\');
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(target_os = "linux")]
fn is_wsl(kernel_lower: &str) -> bool {
    let env_marker = ["WSL_DISTRO_NAME", "WSL_INTEROP"].iter().any(|key| {
        env::var(*key)
            .map(|value| !value.is_empty())
            .unwrap_or(false)
    });
    env_marker || kernel_lower.contains("microsoft") || kernel_lower.contains("wsl")
}

/// Distinguish WSL1 (legacy 4.4 Microsoft kernel) from WSL2.
/// Older WSL2 kernels use `microsoft-standard` without the `WSL2` suffix.
#[cfg(target_os = "linux")]
fn detect_wsl_generation(kernel_lower: &str) -> u8 {
    if kernel_lower.contains("wsl2") || kernel_lower.contains("microsoft-standard") {
        return 2;
    }
    if kernel_lower.contains("microsoft") {
        return 1;
    }
    if std::path::Path::new("/run/WSL").exists() {
        2
    } else {
        1
    }
}

#[cfg(target_os = "linux")]
#[derive(Default)]
struct WslCliInfo {
    wsl_version: Option<String>,
    wslg_version: Option<String>,
    windows_version: Option<String>,
}

#[cfg(target_os = "linux")]
fn wsl_cli_info() -> WslCliInfo {
    let out = cmd_output("wsl.exe", &["--version"]).or_else(|| cmd_output("wsl", &["--version"]));
    match out {
        Some(out) => parse_wsl_cli_output(&out),
        None => WslCliInfo::default(),
    }
}

#[cfg(target_os = "linux")]
fn parse_wsl_cli_output(text: &str) -> WslCliInfo {
    let mut info = WslCliInfo::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key_lower = key.to_lowercase();
        let value = value.trim();
        if !looks_like_version(value) {
            continue;
        }
        if key_lower.contains("wslg") {
            if info.wslg_version.is_none() {
                info.wslg_version = Some(value.to_string());
            }
        } else if key_lower.contains("windows") {
            if info.windows_version.is_none() {
                info.windows_version = Some(value.to_string());
            }
        } else if key_lower.contains("wsl") && info.wsl_version.is_none() {
            info.wsl_version = Some(value.to_string());
        }
    }
    info
}

#[cfg(target_os = "linux")]
fn looks_like_version(value: &str) -> bool {
    match value.chars().next() {
        Some(c) if c.is_ascii_digit() => {}
        _ => return false,
    }
    value.contains('.') && value.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// Query Windows for its edition, host RAM, and battery state.
/// All fields are best effort.
#[cfg(target_os = "linux")]
#[derive(Default)]
struct WindowsHostInfo {
    edition: Option<String>,
    version: Option<String>,
    ram: Option<MemInfo>,
    battery: Option<BatteryInfo>,
    /// Drive letter (`C:`) to detected disk type (`NVMe`, `SSD`, `HDD`, ...).
    disk_types: Vec<(String, String)>,
}

/// Host RAM in WSL: prefer the sum of installed memory modules and fall back
/// to Windows' visible physical memory. Availability comes from Windows'
/// free physical memory.
#[cfg(target_os = "linux")]
fn host_ram_info(
    installed_bytes: Option<u64>,
    visible_kb: Option<u64>,
    free_kb: Option<u64>,
) -> Option<MemInfo> {
    let total = installed_bytes
        .filter(|bytes| *bytes > 0)
        .or_else(|| visible_kb.map(|kb| kb.saturating_mul(1024)))
        .filter(|bytes| *bytes > 0)?;
    let available = free_kb.map(|kb| kb.saturating_mul(1024).min(total));
    Some(MemInfo {
        total,
        available,
        usable: None,
    })
}

#[cfg(target_os = "linux")]
#[derive(Debug, Clone)]
struct HostTemperature {
    hardware: String,
    name: String,
    value: f64,
}

#[cfg(target_os = "linux")]
#[derive(Default)]
struct HostTemperatures {
    cpu: Vec<HostTemperature>,
    gpus: Vec<HostTemperature>,
    disks: Vec<HostTemperature>,
    drive_models: Vec<(String, String)>,
}

#[cfg(target_os = "linux")]
fn parse_host_temperature_output(out: &str) -> HostTemperatures {
    let mut temps = HostTemperatures::default();
    for line in out.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        match parts.as_slice() {
            ["temp", category, hardware, sensor, value] => {
                let Ok(value) = value.trim().replace(',', ".").parse::<f64>() else {
                    continue;
                };
                if !value.is_finite() || !(-40.0..=150.0).contains(&value) {
                    continue;
                }
                let sensor = HostTemperature {
                    hardware: hardware.trim().to_string(),
                    name: sensor.trim().to_string(),
                    value,
                };
                match category.trim() {
                    "cpu" => temps.cpu.push(sensor),
                    "gpu" => temps.gpus.push(sensor),
                    "disk" => temps.disks.push(sensor),
                    _ => {}
                }
            }
            ["drive", letter, model] => {
                let letter = letter.trim();
                let model = model.trim();
                if !letter.is_empty() && !model.is_empty() {
                    temps
                        .drive_models
                        .push((letter.to_string(), model.to_string()));
                }
            }
            _ => {}
        }
    }
    temps
}

#[cfg(target_os = "linux")]
fn windows_temperatures() -> HostTemperatures {
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$script:diskTempSeen = $false
function Emit-Temp($id, $hardware, $name, $value) {
  if ($null -eq $value) { return }
  $text = ([string]$value).Trim()
  if ($text -eq '' -or $text -eq 'NaN') { return }
  $lower = ([string]$id).ToLower()
  $category = 'other'
  if ($lower.StartsWith('/amdcpu/') -or $lower.StartsWith('/intelcpu/') -or $lower.StartsWith('/cpu/') -or $lower -eq 'acpi') { $category = 'cpu' }
  elseif ($lower.StartsWith('/gpu-') -or $lower.StartsWith('/gpu/')) { $category = 'gpu' }
  elseif ($lower.StartsWith('/hdd/') -or $lower.StartsWith('/nvme/') -or $lower.StartsWith('/ssd/') -or $lower.StartsWith('/storage/')) { $category = 'disk'; $script:diskTempSeen = $true }
  if ($category -ne 'other') {
    'temp|' + $category + '|' + (([string]$hardware) -replace '\|',' ') + '|' + (([string]$name) -replace '\|',' ') + '|' + $text
  }
}
function Walk-Lhm($node, $hardware) {
  if ($null -eq $node) { return }
  $hw = $hardware
  if ([string]$node.HardwareId -ne '') { $hw = [string]$node.Text }
  $sid = [string]$node.SensorId
  if ($sid -ne '' -and [string]$node.Type -eq 'Temperature') {
    $text = ''
    $raw = ([string]$node.RawValue).Trim()
    if ($raw -ne '' -and $raw -ne 'NaN') { $text = $raw }
    else {
      $m = [regex]::Match([string]$node.Value, '-?[0-9]+([.,][0-9]+)?')
      if ($m.Success) { $text = $m.Value }
    }
    if ($text -ne '') {
      $parsed = 0.0
      if ([double]::TryParse(($text -replace ',','.'), [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$parsed)) {
        Emit-Temp $sid $hw ([string]$node.Text) $parsed
      }
    }
  }
  foreach ($child in @($node.Children)) { Walk-Lhm $child $hw }
}
$portOpen = $false
try {
  $client = New-Object System.Net.Sockets.TcpClient
  $async = $client.BeginConnect('127.0.0.1', 8085, $null, $null)
  if ($async.AsyncWaitHandle.WaitOne(100)) { $client.EndConnect($async); $portOpen = $true }
  $client.Close()
} catch {}
if ($portOpen) {
  try {
    $data = Invoke-RestMethod -Uri 'http://127.0.0.1:8085/data.json' -TimeoutSec 2 -ErrorAction Stop
    Walk-Lhm $data ''
  } catch {}
}
foreach ($ns in @('root/LibreHardwareMonitor', 'root/OpenHardwareMonitor')) {
  $hw = @{}
  Get-CimInstance -Namespace $ns -ClassName Hardware -ErrorAction SilentlyContinue | ForEach-Object { $hw[$_.Identifier] = [string]$_.Name }
  Get-CimInstance -Namespace $ns -ClassName Sensor -ErrorAction SilentlyContinue | Where-Object { $_.SensorType -eq 'Temperature' -and $_.Value -ne $null } | ForEach-Object {
    $hardware = $hw[$_.Parent]
    if (-not $hardware) { $hardware = [string]$_.Parent }
    Emit-Temp ([string]$_.Identifier) $hardware ([string]$_.Name) ([double]$_.Value)
  }
}
Get-CimInstance -Namespace root/WMI -ClassName MSAcpi_ThermalZoneTemperature -ErrorAction SilentlyContinue | ForEach-Object {
  if ($_.CurrentTemperature -gt 0) {
    $c = [math]::Round(([double]$_.CurrentTemperature / 10.0) - 273.15, 1)
    Emit-Temp 'acpi' ([string]$_.InstanceName) 'Thermal Zone' $c
  }
}
if (-not $script:diskTempSeen) {
  Get-PhysicalDisk -ErrorAction SilentlyContinue | ForEach-Object {
    $disk = $_
    $rel = $disk | Get-StorageReliabilityCounter -ErrorAction SilentlyContinue
    if ($rel -and $rel.Temperature -and $rel.Temperature -gt 0) {
      Emit-Temp ('/hdd/' + [string]$disk.FriendlyName) ([string]$disk.FriendlyName) 'Temperature' ([double]$rel.Temperature)
    }
  }
}
if ($script:diskTempSeen) {
  $pmap = @{}
  $models = @{}
  Get-CimInstance -ClassName Win32_DiskDrive -ErrorAction SilentlyContinue | ForEach-Object { $models[$_.DeviceID] = [string]$_.Model }
  Get-CimInstance -ClassName Win32_DiskDriveToDiskPartition -ErrorAction SilentlyContinue | ForEach-Object { $pmap[$_.Dependent.DeviceID] = $_.Antecedent.DeviceID }
  Get-CimInstance -ClassName Win32_LogicalDiskToPartition -ErrorAction SilentlyContinue | ForEach-Object {
    $disk = $pmap[$_.Antecedent.DeviceID]
    $model = if ($disk) { $models[$disk] } else { $null }
    if ($model) { 'drive|' + [string]$_.Dependent.DeviceID + '|' + $model }
  }
}
exit 0
"#;
    cmd_output(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
    .map(|out| parse_host_temperature_output(&out))
    .unwrap_or_default()
}

#[cfg(target_os = "linux")]
fn select_host_cpu_temperature(sensors: &[HostTemperature]) -> Option<f64> {
    const PREFERRED: &[&str] = &[
        "Core (Tdie)",
        "Core (Tctl/Tdie)",
        "Core (Tctl)",
        "CPU Package",
        "Package",
        "Tdie",
        "Tctl",
        "Package id 0",
        "Thermal Zone",
    ];
    for preferred in PREFERRED {
        if let Some(sensor) = sensors
            .iter()
            .find(|sensor| sensor.name.eq_ignore_ascii_case(preferred))
        {
            return Some(sensor.value);
        }
    }
    sensors
        .iter()
        .filter(|sensor| !sensor.name.to_lowercase().contains("distance to tjmax"))
        .map(|sensor| sensor.value)
        .reduce(f64::max)
}

#[cfg(target_os = "linux")]
fn normalize_disk_model(model: &str) -> String {
    let mut lower = model.trim().to_lowercase();
    for suffix in [" usb device", " scsi disk device"] {
        if let Some(stripped) = lower.strip_suffix(suffix) {
            lower = stripped.trim_end().to_string();
        }
    }
    lower
}

#[cfg(target_os = "linux")]
fn disk_models_match(left: &str, right: &str) -> bool {
    let left = normalize_disk_model(left);
    let right = normalize_disk_model(right);
    !left.is_empty()
        && !right.is_empty()
        && (left == right || left.contains(&right) || right.contains(&left))
}

#[cfg(target_os = "linux")]
fn host_gpu_temperature(sensors: &[HostTemperature], gpu_name: &str) -> Option<f64> {
    let matching: Vec<&HostTemperature> = sensors
        .iter()
        .filter(|sensor| {
            let hardware = sensor.hardware.to_lowercase();
            let gpu = gpu_name.to_lowercase();
            !hardware.is_empty()
                && !gpu.is_empty()
                && (hardware.contains(&gpu) || gpu.contains(&hardware))
        })
        .collect();
    if let Some(sensor) = matching
        .iter()
        .find(|sensor| sensor.name.to_lowercase().contains("core"))
    {
        return Some(sensor.value);
    }
    matching.iter().map(|sensor| sensor.value).reduce(f64::max)
}

#[cfg(target_os = "linux")]
fn apply_host_gpu_temperatures(gpus: &mut [Gpu], host: &HostTemperatures) {
    for gpu in gpus.iter_mut().filter(|gpu| gpu.temperature_c.is_none()) {
        if let Some(temp) = host_gpu_temperature(&host.gpus, &gpu.name) {
            gpu.temperature_c = Some(temp);
        }
    }
    for gpu in gpus.iter_mut().filter(|gpu| gpu.temperature_c.is_none()) {
        if let Some(sensor) = host.gpus.first() {
            gpu.temperature_c = Some(sensor.value);
        }
    }
}

#[cfg(target_os = "linux")]
fn apply_windows_disk_types(disks: &mut [DiskInfo], types: &[(String, String)]) {
    for disk in disks.iter_mut() {
        if let Some((_, kind)) = types
            .iter()
            .find(|(letter, _)| letter.eq_ignore_ascii_case(&disk.name))
        {
            disk.kind = kind.clone();
        }
    }
}

#[cfg(target_os = "linux")]
fn apply_host_disk_temperatures(disks: &mut [DiskInfo], host: &HostTemperatures) {
    for disk in disks.iter_mut().filter(|disk| disk.temperature_c.is_none()) {
        let Some((_, model)) = host
            .drive_models
            .iter()
            .find(|(letter, _)| letter.eq_ignore_ascii_case(&disk.name))
        else {
            continue;
        };
        let temps = host
            .disks
            .iter()
            .filter(|sensor| disk_models_match(&sensor.hardware, model))
            .map(|sensor| sensor.value);
        disk.temperature_c = temps.reduce(f64::max);
    }
}

#[cfg(target_os = "linux")]
fn windows_host_info() -> WindowsHostInfo {
    let script = concat!(
        "$os = Get-CimInstance Win32_OperatingSystem; ",
        "'edition|' + $os.Caption; ",
        "'version|' + $os.Version; ",
        "'mem_visible|' + $os.TotalVisibleMemorySize; ",
        "'mem_free|' + $os.FreePhysicalMemory; ",
        "$mem = (Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue | Measure-Object -Property Capacity -Sum).Sum; ",
        "if ($mem) { 'mem_installed|' + $mem }; ",
        "$b = Get-CimInstance -Namespace root/WMI -ClassName BatteryStatus -ErrorAction SilentlyContinue | ",
        "Where-Object { $_.Active -eq $true -and $_.Discharging -eq $true } | Select-Object -First 1; ",
        "if ($b -and $b.FullChargedCapacity -gt 0) { ",
        "$pct = [math]::Round(100 * $b.RemainingCapacity / $b.FullChargedCapacity); ",
        "$mins = if ($b.DischargeRate -gt 0) { [math]::Round(60 * $b.RemainingCapacity / $b.DischargeRate) } else { -1 }; ",
        "'battery|' + $pct + '|' + $mins",
        "}; ",
        "$pd = @{}; ",
        "Get-CimInstance -Namespace root/Microsoft/Windows/Storage -ClassName MSFT_PhysicalDisk -ErrorAction SilentlyContinue | ForEach-Object { ",
        "$media = [int]$_.MediaType; $bus = [int]$_.BusType; $type = 'Disk'; ",
        "if ($bus -eq 17) { $type = 'NVMe' } elseif ($media -eq 4) { $type = 'SSD' } ",
        "elseif ($media -eq 3) { $type = 'HDD' } elseif ($media -eq 5) { $type = 'SCM' } ",
        "elseif ($bus -eq 7) { $type = 'USB' }; ",
        "$pd[[string]$_.DeviceId] = $type",
        "}; ",
        "$parts = @{}; ",
        "Get-CimInstance -ClassName Win32_DiskDriveToDiskPartition -ErrorAction SilentlyContinue | ",
        "ForEach-Object { $parts[$_.Dependent.DeviceID] = $_.Antecedent.DeviceID }; ",
        "Get-CimInstance -ClassName Win32_LogicalDiskToPartition -ErrorAction SilentlyContinue | ForEach-Object { ",
        "$disk = $parts[$_.Antecedent.DeviceID]; ",
        "if ($disk -match 'PHYSICALDRIVE(\\d+)' -and $pd.ContainsKey($Matches[1])) { ",
        "'disktype|' + $_.Dependent.DeviceID + '|' + $pd[$Matches[1]]",
        "}",
        "}; exit 0"
    );

    let mut edition = None;
    let mut version = None;
    let mut battery = None;
    let mut mem_installed = None;
    let mut mem_visible_kb = None;
    let mut mem_free_kb = None;
    let mut disk_types = Vec::new();

    if let Some(out) = cmd_output(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    ) {
        for line in out.lines() {
            let Some((key, value)) = line.split_once('|') else {
                continue;
            };
            match key.trim() {
                "edition" => {
                    let value = value.trim();
                    let value = value.strip_prefix("Microsoft ").unwrap_or(value).trim();
                    if !value.is_empty() {
                        edition = Some(value.to_string());
                    }
                }
                "version" => {
                    let value = value.trim();
                    if !value.is_empty() {
                        version = Some(value.to_string());
                    }
                }
                "mem_installed" => {
                    mem_installed = value.trim().parse::<u64>().ok();
                }
                "mem_visible" => {
                    mem_visible_kb = value.trim().parse::<u64>().ok();
                }
                "mem_free" => {
                    mem_free_kb = value.trim().parse::<u64>().ok();
                }
                "battery" => {
                    let mut parts = value.split('|');
                    let percent = parts
                        .next()
                        .and_then(|part| part.trim().parse::<f64>().ok())
                        .map(|percent| percent.clamp(0.0, 100.0));
                    let minutes = parts
                        .next()
                        .and_then(|part| part.trim().parse::<f64>().ok());
                    if let Some(percent) = percent {
                        battery = Some(BatteryInfo {
                            percent,
                            state: "Discharging".to_string(),
                            time_remaining_secs: minutes
                                .filter(|minutes| *minutes >= 0.0)
                                .map(|minutes| (minutes * 60.0) as u64),
                        });
                    }
                }
                "disktype" => {
                    let mut parts = value.split('|');
                    let letter = parts.next().map(str::trim).unwrap_or("");
                    let kind = parts.next().map(str::trim).unwrap_or("");
                    if !letter.is_empty() && !kind.is_empty() {
                        disk_types.push((letter.to_string(), kind.to_string()));
                    }
                }
                _ => {}
            }
        }
    }

    if edition.is_none() {
        edition = windows_edition_fallback();
    }
    WindowsHostInfo {
        edition,
        version,
        ram: host_ram_info(mem_installed, mem_visible_kb, mem_free_kb),
        battery,
        disk_types,
    }
}

#[cfg(target_os = "linux")]
fn windows_edition_fallback() -> Option<String> {
    let out = cmd_output(
        "reg.exe",
        &[
            "query",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "/v",
            "ProductName",
        ],
    )?;
    for line in out.lines() {
        if let Some(idx) = line.find("REG_SZ") {
            let value = line[idx + "REG_SZ".len()..].trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn parse_temp_millidegrees(raw: &str) -> Option<f64> {
    let value = raw.trim().parse::<f64>().ok()?;
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    let celsius = value / 1000.0;
    if (-40.0..=150.0).contains(&celsius) {
        Some(celsius)
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn read_temp_file(path: &std::path::Path) -> Option<f64> {
    parse_temp_millidegrees(&read_trim(&path.to_string_lossy())?)
}

#[cfg(target_os = "linux")]
fn hwmon_primary_temp(dir: &std::path::Path) -> Option<f64> {
    if let Some(temp) = read_temp_file(&dir.join("temp1_input")) {
        return Some(temp);
    }
    let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("temp") && name.ends_with("_input"))
                .unwrap_or(false)
        })
        .collect();
    paths.sort();
    paths.iter().find_map(|path| read_temp_file(path))
}

#[cfg(target_os = "linux")]
fn hwmon_dirs() -> Vec<(String, std::path::PathBuf)> {
    let Ok(entries) = std::fs::read_dir("/sys/class/hwmon") else {
        return Vec::new();
    };
    let mut dirs: Vec<(String, std::path::PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .map(|path| {
            let name = read_trim(&path.join("name").to_string_lossy())
                .unwrap_or_default()
                .to_lowercase();
            (name, path)
        })
        .collect();
    dirs.sort_by(|left, right| left.1.cmp(&right.1));
    dirs
}

#[cfg(target_os = "linux")]
fn thermal_zone_cpu_temp() -> Option<f64> {
    let entries = std::fs::read_dir("/sys/class/thermal").ok()?;
    let mut temps = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.starts_with("thermal_zone"))
            .unwrap_or(false)
        {
            continue;
        }
        let zone_type = read_trim(&path.join("type").to_string_lossy())
            .unwrap_or_default()
            .to_lowercase();
        if zone_type.contains("cpu")
            || zone_type.contains("x86_pkg")
            || zone_type.contains("soc_thermal")
            || zone_type == "acpitz"
        {
            if let Some(temp) = read_temp_file(&path.join("temp")) {
                temps.push(temp);
            }
        }
    }
    temps.into_iter().reduce(f64::max)
}

#[cfg(target_os = "linux")]
fn cpu_temperature_linux() -> Option<f64> {
    let mut temps = Vec::new();
    for (name, dir) in hwmon_dirs() {
        let is_cpu = name.contains("cpu")
            || matches!(
                name.as_str(),
                "coretemp" | "k10temp" | "zenpower" | "soc_thermal" | "acpitz"
            );
        if is_cpu {
            if let Some(temp) = hwmon_primary_temp(&dir) {
                temps.push(temp);
            }
        }
    }
    temps
        .into_iter()
        .reduce(f64::max)
        .or_else(thermal_zone_cpu_temp)
}

#[cfg(target_os = "linux")]
fn disk_temperature_linux(source: &str) -> Option<f64> {
    if !source.starts_with("/dev/") {
        return None;
    }
    let name = source.rsplit('/').next()?;
    let base = base_block_name(name).unwrap_or_else(|| name.to_string());
    let direct = format!("/sys/class/block/{base}/device/hwmon");
    if let Ok(entries) = std::fs::read_dir(&direct) {
        let mut dirs: Vec<std::path::PathBuf> =
            entries.flatten().map(|entry| entry.path()).collect();
        dirs.sort();
        for dir in dirs {
            if let Some(temp) = hwmon_primary_temp(&dir) {
                return Some(temp);
            }
        }
    }
    let target = std::fs::canonicalize(format!("/sys/class/block/{base}/device")).ok();
    for (name, dir) in hwmon_dirs() {
        if !matches!(name.as_str(), "drivetemp" | "nvme") {
            continue;
        }
        let device = std::fs::canonicalize(dir.join("device")).ok();
        let matches = device
            .as_ref()
            .map(|device| {
                target
                    .as_ref()
                    .map(|target| target == device)
                    .unwrap_or(false)
                    || device.to_string_lossy().contains(&format!("/block/{base}"))
                    || device
                        .file_name()
                        .and_then(|name| name.to_str())
                        .map(|name| base.starts_with(name))
                        .unwrap_or(false)
            })
            .unwrap_or(false);
        if matches {
            if let Some(temp) = hwmon_primary_temp(&dir) {
                return Some(temp);
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn apply_gpu_temperatures_linux(gpus: &mut [Gpu]) {
    let sensors: Vec<(String, f64)> = hwmon_dirs()
        .into_iter()
        .filter_map(|(name, dir)| {
            if matches!(name.as_str(), "amdgpu" | "radeon" | "nouveau" | "i915") {
                hwmon_primary_temp(&dir).map(|temp| (name, temp))
            } else {
                None
            }
        })
        .collect();
    for (sensor, temp) in sensors {
        let matched = match sensor.as_str() {
            "amdgpu" | "radeon" => gpus.iter_mut().find(|gpu| {
                gpu.temperature_c.is_none() && {
                    let name = gpu.name.to_lowercase();
                    name.contains("amd") || name.contains("radeon")
                }
            }),
            "nouveau" => gpus.iter_mut().find(|gpu| {
                gpu.temperature_c.is_none() && gpu.name.to_lowercase().contains("nvidia")
            }),
            "i915" => gpus.iter_mut().find(|gpu| {
                gpu.temperature_c.is_none() && gpu.name.to_lowercase().contains("intel")
            }),
            _ => None,
        };
        if let Some(gpu) = matched {
            gpu.temperature_c = Some(temp);
        } else if let Some(gpu) = gpus.iter_mut().find(|gpu| gpu.temperature_c.is_none()) {
            gpu.temperature_c = Some(temp);
        }
    }
}

#[cfg(target_os = "linux")]
fn cpu_linux(temperatures: bool) -> CpuInfo {
    let cpuinfo = read_file("/proc/cpuinfo").unwrap_or_default();
    let model = cpu_model_linux(&cpuinfo)
        .or_else(|| read_trim("/proc/device-tree/model").map(|m| m.trim_matches('\0').to_string()))
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| "Unknown".to_string());
    CpuInfo {
        model,
        cores: physical_cores_linux(&cpuinfo),
        threads: count_cpus_linux(&cpuinfo),
        temperature_c: if temperatures {
            cpu_temperature_linux()
        } else {
            None
        },
    }
}

/// Count physical cores using sysfs topology, /proc/cpuinfo pairs or the
/// `cpu cores` field as a last resort.
#[cfg(target_os = "linux")]
fn physical_cores_linux(cpuinfo: &str) -> Option<u64> {
    use std::collections::BTreeSet;

    if let Ok(entries) = std::fs::read_dir("/sys/devices/system/cpu") {
        let mut pairs = BTreeSet::new();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let Some(number) = name.strip_prefix("cpu") else {
                continue;
            };
            if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let topology = entry.path().join("topology");
            let core_id = read_trim(&format!("{}/core_id", topology.display()));
            if let Some(core_id) = core_id {
                let package_id = read_trim(&format!("{}/physical_package_id", topology.display()))
                    .unwrap_or_else(|| "0".to_string());
                pairs.insert((package_id, core_id));
            }
        }
        if !pairs.is_empty() {
            return Some(pairs.len() as u64);
        }
    }

    let mut pairs = BTreeSet::new();
    let mut current_package: Option<String> = None;
    let mut current_core: Option<String> = None;
    for line in cpuinfo.lines() {
        if line.trim().is_empty() {
            if let Some(core) = current_core.take() {
                let package = current_package.take().unwrap_or_else(|| "0".to_string());
                pairs.insert((package, core));
            }
            current_package = None;
            continue;
        }
        let Some((field, value)) = line.split_once(':') else {
            continue;
        };
        match field.trim() {
            "physical id" => current_package = Some(value.trim().to_string()),
            "core id" => current_core = Some(value.trim().to_string()),
            _ => {}
        }
    }
    if let Some(core) = current_core {
        let package = current_package.unwrap_or_else(|| "0".to_string());
        pairs.insert((package, core));
    }
    if !pairs.is_empty() {
        return Some(pairs.len() as u64);
    }

    cpuinfo_value(cpuinfo, "cpu cores").and_then(|value| value.parse::<u64>().ok())
}

#[cfg(target_os = "linux")]
fn cpuinfo_value<'a>(cpuinfo: &'a str, key: &str) -> Option<&'a str> {
    for line in cpuinfo.lines() {
        let Some((field, value)) = line.split_once(':') else {
            continue;
        };
        if field.trim() == key {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn cpu_model_linux(cpuinfo: &str) -> Option<String> {
    for key in ["model name", "Hardware", "Model", "Processor", "cpu model"] {
        if let Some(value) = cpuinfo_value(cpuinfo, key) {
            return Some(value.to_string());
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn count_cpus_linux(cpuinfo: &str) -> Option<u64> {
    let count = cpuinfo
        .lines()
        .filter(|line| {
            line.split_once(':')
                .map(|(field, _)| field.trim() == "processor")
                .unwrap_or(false)
        })
        .count() as u64;
    if count > 0 {
        Some(count)
    } else {
        std::thread::available_parallelism()
            .ok()
            .map(|n| n.get() as u64)
    }
}

#[cfg(target_os = "linux")]
fn ram_linux() -> Option<MemInfo> {
    let content = read_file("/proc/meminfo")?;
    let total = meminfo_bytes(&content, "MemTotal")?;
    let available = meminfo_bytes(&content, "MemAvailable").or_else(|| {
        let free = meminfo_bytes(&content, "MemFree")?;
        let buffers = meminfo_bytes(&content, "Buffers").unwrap_or(0);
        let cached = meminfo_bytes(&content, "Cached").unwrap_or(0);
        Some(free + buffers + cached)
    });
    Some(MemInfo {
        total,
        available,
        usable: None,
    })
}

#[cfg(target_os = "linux")]
fn meminfo_bytes(content: &str, key: &str) -> Option<u64> {
    for line in content.lines() {
        let Some((field, rest)) = line.split_once(':') else {
            continue;
        };
        if field.trim() != key {
            continue;
        }
        let mut tokens = rest.split_whitespace();
        let number: u64 = tokens.next()?.parse().ok()?;
        // Linux reports memory in kB; values without a unit are treated as kB too.
        return Some(number.saturating_mul(1024));
    }
    None
}

#[cfg(target_os = "linux")]
fn uptime_linux() -> Option<u64> {
    read_trim("/proc/uptime").and_then(|text| {
        text.split_whitespace()
            .next()
            .and_then(|value| value.parse::<f64>().ok())
            .map(|seconds| seconds.max(0.0) as u64)
    })
}

#[cfg(target_os = "linux")]
fn loadavg_linux() -> Option<f64> {
    let content = read_file("/proc/loadavg")?;
    content
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value >= 0.0)
}

#[cfg(target_os = "linux")]
fn gpus_linux(is_wsl: bool) -> Vec<Gpu> {
    let mut gpus = nvidia_gpus();

    if is_wsl {
        // lspci inside WSL only lists virtual devices (e.g. Microsoft Basic
        // Render Driver), so it is not useful here. When nvidia-smi is not
        // available (AMD/Intel GPUs), ask Windows for the adapters.
        if gpus.is_empty() {
            gpus = windows_gpus();
        }
        apply_gpu_temperatures_linux(&mut gpus);
        return gpus;
    }

    let mesa = mesa_version();
    let lspci = lspci_entries();
    if lspci.is_empty() {
        // No lspci: fall back to scanning PCI devices in sysfs.
        for gpu in gpus_from_sysfs(mesa.as_deref()) {
            push_gpu_unique(&mut gpus, gpu);
        }
    } else {
        for (slot, name) in lspci {
            let lower = name.to_lowercase();
            if is_duplicate_gpu(&gpus, &name, &lower) {
                continue;
            }
            let dir = pci_device_dir(&slot);
            let vram = match vram_from_device_path(&dir) {
                Some(vram) => vram,
                None if lower.contains("intel") => Vram::Shared,
                None => Vram::Unknown,
            };
            let driver = linux_driver_for_device(&dir, &lower, mesa.as_deref());
            gpus.push(Gpu {
                name,
                vram,
                driver,
                temperature_c: None,
            });
        }
    }

    apply_gpu_temperatures_linux(&mut gpus);
    gpus
}

#[cfg(target_os = "linux")]
fn is_duplicate_gpu(gpus: &[Gpu], name: &str, lower: &str) -> bool {
    gpus.iter().any(|gpu| gpu.name.eq_ignore_ascii_case(name))
        || (lower.contains("nvidia")
            && gpus
                .iter()
                .any(|gpu| gpu.name.to_lowercase().contains("nvidia")))
}

#[cfg(target_os = "linux")]
fn push_gpu_unique(gpus: &mut Vec<Gpu>, gpu: Gpu) {
    let lower = gpu.name.to_lowercase();
    if !is_duplicate_gpu(gpus, &gpu.name, &lower) {
        gpus.push(gpu);
    }
}

#[cfg(target_os = "linux")]
fn nvidia_gpus() -> Vec<Gpu> {
    let Some(out) = cmd_output(
        "nvidia-smi",
        &[
            "--query-gpu=name,memory.used,memory.total,driver_version,temperature.gpu",
            "--format=csv,noheader,nounits",
        ],
    ) else {
        return Vec::new();
    };
    let cuda = nvidia_cuda_version();
    out.lines()
        .filter_map(|line| parse_nvidia_line(line, cuda.as_deref()))
        .collect()
}

#[cfg(target_os = "linux")]
fn nvidia_cuda_version() -> Option<String> {
    let out = cmd_output("nvidia-smi", &[])?;
    for line in out.lines() {
        let Some(idx) = line.find("CUDA Version:") else {
            continue;
        };
        let rest = &line[idx + "CUDA Version:".len()..];
        let token = rest.split_whitespace().next()?.trim_matches('|').trim();
        if token
            .chars()
            .next()
            .map(|c| c.is_ascii_digit())
            .unwrap_or(false)
        {
            return Some(token.to_string());
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn parse_nvidia_line(line: &str, cuda: Option<&str>) -> Option<Gpu> {
    // Query order: name, memory.used, memory.total, driver_version, temperature.gpu.
    // rsplitn reverses that, so a GPU name containing a comma cannot break it.
    let parts: Vec<&str> = line.rsplitn(5, ',').map(str::trim).collect();
    if parts.len() != 5 {
        return None;
    }
    let name = parts[4];
    if name.is_empty() {
        return None;
    }

    let to_bytes = |value: &str| {
        value
            .parse::<f64>()
            .ok()
            .filter(|mib| mib.is_finite() && *mib >= 0.0)
            .map(|mib| (mib * 1024.0 * 1024.0) as u64)
    };
    let total = to_bytes(parts[2]).filter(|total| *total > 0);
    let used = to_bytes(parts[3]);
    let vram = match (used, total) {
        (Some(used), Some(total)) => Vram::UsedTotal {
            used: used.min(total),
            total,
        },
        (None, Some(total)) => Vram::TotalOnly { total },
        _ => Vram::Unknown,
    };

    let temperature_c = parts[0]
        .parse::<f64>()
        .ok()
        .filter(|temp| temp.is_finite() && (-40.0..=150.0).contains(temp));
    let driver_version = parts[1];
    let driver = match (driver_version.is_empty(), cuda) {
        (false, Some(cuda)) => Some(format!("{driver_version} (CUDA {cuda})")),
        (false, None) => Some(driver_version.to_string()),
        (true, Some(cuda)) => Some(format!("CUDA {cuda}")),
        (true, None) => None,
    };

    Some(Gpu {
        name: name.to_string(),
        vram,
        driver,
        temperature_c,
    })
}

#[cfg(target_os = "linux")]
fn lspci_entries() -> Vec<(String, String)> {
    let Some(out) = cmd_output("lspci", &["-D"]).or_else(|| cmd_output("lspci", &[])) else {
        return Vec::new();
    };

    let mut entries = Vec::new();
    for line in out.lines() {
        let Some((slot, rest)) = line.split_once(' ') else {
            continue;
        };
        let Some((class, description)) = rest.split_once(':') else {
            continue;
        };
        let class_lower = class.to_lowercase();
        let is_display = class_lower.contains("vga compatible controller")
            || class_lower.contains("3d controller")
            || class_lower.contains("display controller");
        if !is_display {
            continue;
        }
        let name = clean_pci_name(description);
        if !name.is_empty() {
            entries.push((slot.trim().to_string(), name));
        }
    }
    entries
}

#[cfg(target_os = "linux")]
fn clean_pci_name(description: &str) -> String {
    let description = description.trim();
    if let Some(idx) = description.rfind(" (rev ") {
        return description[..idx].trim().to_string();
    }
    description.to_string()
}

#[cfg(target_os = "linux")]
fn pci_device_dir(slot: &str) -> String {
    let slot = slot.trim();
    if slot.matches(':').count() >= 2 {
        format!("/sys/bus/pci/devices/{slot}")
    } else {
        format!("/sys/bus/pci/devices/0000:{slot}")
    }
}

#[cfg(target_os = "linux")]
fn vram_from_device_path(dir: &str) -> Option<Vram> {
    let total: u64 = read_trim(&format!("{dir}/mem_info_vram_total"))?
        .parse()
        .ok()?;
    if total == 0 {
        return None;
    }
    let used = read_trim(&format!("{dir}/mem_info_vram_used")).and_then(|s| s.parse::<u64>().ok());
    Some(match used {
        Some(used) => Vram::UsedTotal {
            used: used.min(total),
            total,
        },
        None => Vram::TotalOnly { total },
    })
}

#[cfg(target_os = "linux")]
fn mesa_version() -> Option<String> {
    let out = cmd_output("glxinfo", &["-B"])?;
    for line in out.lines() {
        let Some(idx) = line.find("Mesa ") else {
            continue;
        };
        let rest = &line[idx + "Mesa ".len()..];
        let token = rest
            .split_whitespace()
            .next()?
            .trim_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '.'));
        if token
            .chars()
            .next()
            .map(|c| c.is_ascii_digit())
            .unwrap_or(false)
        {
            return Some(token.to_string());
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn linux_driver_for_device(dir: &str, name_lower: &str, mesa: Option<&str>) -> Option<String> {
    let driver = std::fs::read_link(format!("{dir}/driver"))
        .ok()
        .and_then(|target| {
            target
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .filter(|name| !name.is_empty());

    let amd =
        name_lower.contains("amd") || name_lower.contains("ati") || name_lower.contains("radeon");
    let intel = name_lower.contains("intel");

    match driver {
        Some(driver) => match (amd || intel, mesa) {
            (true, Some(mesa)) => Some(format!("{driver} (Mesa {mesa})")),
            _ => Some(driver),
        },
        None if amd => Some(match mesa {
            Some(mesa) => format!("amdgpu (Mesa {mesa})"),
            None => "amdgpu".to_string(),
        }),
        None if intel => Some(match mesa {
            Some(mesa) => format!("i915 (Mesa {mesa})"),
            None => "i915".to_string(),
        }),
        None => None,
    }
}

#[cfg(target_os = "linux")]
fn gpus_from_sysfs(mesa: Option<&str>) -> Vec<Gpu> {
    let Ok(entries) = std::fs::read_dir("/sys/bus/pci/devices") else {
        return Vec::new();
    };

    let mut gpus = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path().to_string_lossy().into_owned();
        let class = read_trim(&format!("{dir}/class"))
            .unwrap_or_default()
            .to_lowercase();
        if !class.starts_with("0x03") {
            continue;
        }
        let vendor = read_trim(&format!("{dir}/vendor"))
            .unwrap_or_default()
            .to_lowercase();
        if vendor.is_empty() {
            continue;
        }
        let device = read_trim(&format!("{dir}/device"))
            .unwrap_or_default()
            .to_lowercase();
        let vendor_name = match vendor.as_str() {
            "0x10de" => "NVIDIA",
            "0x1002" => "AMD",
            "0x8086" => "Intel",
            "0x1af4" => "Virtio",
            _ => "PCI",
        };
        let name = format!(
            "{vendor_name} GPU ({}:{})",
            vendor.trim_start_matches("0x"),
            device.trim_start_matches("0x")
        );
        let vram = match vram_from_device_path(&dir) {
            Some(vram) => vram,
            None if vendor == "0x8086" => Vram::Shared,
            None => Vram::Unknown,
        };
        let driver = linux_driver_for_device(&dir, &name.to_lowercase(), mesa);
        gpus.push(Gpu {
            name,
            vram,
            driver,
            temperature_c: None,
        });
    }
    gpus
}

#[cfg(target_os = "linux")]
fn windows_gpus() -> Vec<Gpu> {
    let script = "Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name + '|' + $_.DriverVersion }; exit 0";
    let Some(out) = cmd_output(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    ) else {
        return Vec::new();
    };
    out.lines().filter_map(parse_windows_gpu_line).collect()
}

#[cfg(target_os = "linux")]
fn parse_windows_gpu_line(line: &str) -> Option<Gpu> {
    let (name, version) = line.split_once('|').unwrap_or((line, ""));
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let lower = name.to_lowercase();
    if lower.contains("microsoft basic") || lower.contains("remote display") {
        return None;
    }
    let version = version.trim();
    let driver = if version.is_empty() {
        None
    } else {
        Some(version.to_string())
    };
    Some(Gpu {
        name: name.to_string(),
        vram: Vram::Unknown,
        driver,
        temperature_c: None,
    })
}

#[cfg(target_os = "linux")]
fn read_f64(path: &str) -> Option<f64> {
    read_trim(path)?.parse::<f64>().ok()
}

#[cfg(target_os = "linux")]
fn battery_linux() -> Option<BatteryInfo> {
    let entries = std::fs::read_dir("/sys/class/power_supply").ok()?;

    let mut count = 0usize;
    let mut capacity_sum = 0.0;
    let mut energy_full_sum = 0.0;
    let mut energy_now_sum = 0.0;
    let mut power_sum = 0.0;
    let mut has_energy = true;

    for entry in entries.flatten() {
        let dir = entry.path().to_string_lossy().into_owned();
        let kind = read_trim(&format!("{dir}/type")).unwrap_or_default();
        if !kind.eq_ignore_ascii_case("Battery") {
            continue;
        }
        let status = read_trim(&format!("{dir}/status")).unwrap_or_default();
        if !status.eq_ignore_ascii_case("Discharging") {
            continue;
        }
        count += 1;
        capacity_sum += read_f64(&format!("{dir}/capacity")).unwrap_or(0.0);

        let voltage = read_f64(&format!("{dir}/voltage_now"));
        let energy_full = read_f64(&format!("{dir}/energy_full")).or_else(|| {
            let charge = read_f64(&format!("{dir}/charge_full"))?;
            let voltage = voltage?;
            Some(charge * voltage / 1_000_000.0)
        });
        let energy_now = read_f64(&format!("{dir}/energy_now")).or_else(|| {
            let charge = read_f64(&format!("{dir}/charge_now"))?;
            let voltage = voltage?;
            Some(charge * voltage / 1_000_000.0)
        });
        let power = read_f64(&format!("{dir}/power_now")).or_else(|| {
            let current = read_f64(&format!("{dir}/current_now"))?;
            let voltage = voltage?;
            Some(current.abs() * voltage / 1_000_000.0)
        });

        match (energy_full, energy_now) {
            (Some(full), Some(now)) if full > 0.0 => {
                energy_full_sum += full;
                energy_now_sum += now;
                if let Some(power) = power {
                    power_sum += power.abs();
                }
            }
            _ => has_energy = false,
        }
    }

    if count == 0 {
        return None;
    }

    let percent = if has_energy && energy_full_sum > 0.0 {
        (energy_now_sum / energy_full_sum * 100.0).clamp(0.0, 100.0)
    } else {
        (capacity_sum / count as f64).clamp(0.0, 100.0)
    };
    let time_remaining_secs = if power_sum > 0.0 && energy_now_sum > 0.0 {
        Some((energy_now_sum / power_sum * 3600.0) as u64)
    } else {
        None
    };

    Some(BatteryInfo {
        percent,
        state: "Discharging".to_string(),
        time_remaining_secs,
    })
}

#[cfg(target_os = "linux")]
fn disks_linux(temperatures: bool) -> Vec<DiskInfo> {
    use std::collections::BTreeSet;

    struct DfRow {
        source: String,
        fstype: String,
        total: u64,
        used: u64,
        mount: String,
    }

    let (out, has_type) = match cmd_output("df", &["-P", "-T", "-k"]) {
        Some(out) => (out, true),
        None => match cmd_output("df", &["-P", "-k"]) {
            Some(out) => (out, false),
            None => return Vec::new(),
        },
    };

    let mut rows = Vec::new();
    for line in out.lines().skip(1) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let (source, fstype, total_index, used_index, mount_index) = if has_type {
            if tokens.len() < 7 {
                continue;
            }
            (tokens[0], tokens[1].to_string(), 2usize, 3usize, 6usize)
        } else {
            if tokens.len() < 6 {
                continue;
            }
            (tokens[0], String::new(), 1usize, 2usize, 5usize)
        };
        let Ok(total_blocks) = tokens[total_index].parse::<u64>() else {
            continue;
        };
        let Ok(used_blocks) = tokens[used_index].parse::<u64>() else {
            continue;
        };
        let total = total_blocks.saturating_mul(1024);
        if total == 0 {
            continue;
        }
        rows.push(DfRow {
            source: source.to_string(),
            fstype,
            total,
            used: used_blocks.saturating_mul(1024).min(total),
            mount: tokens[mount_index..].join(" "),
        });
    }

    let mut root: Option<DiskInfo> = None;
    let mut others: Vec<DiskInfo> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();

    for row in rows {
        let temperature_c = if temperatures {
            disk_temperature_linux(&row.source)
        } else {
            None
        };
        // The distro disk is the root filesystem and always goes first.
        if row.mount == "/" {
            if root.is_none() {
                seen.insert(row.source.clone());
                root = Some(DiskInfo {
                    name: "/ ".to_string(),
                    kind: "Distro".to_string(),
                    total: row.total,
                    used: row.used,
                    temperature_c,
                });
            }
            continue;
        }

        // Windows drives mounted in WSL (C:\, D:\, ...), usually at /c, /mnt/c...
        if let Some(name) = windows_drive_name(&row.source) {
            let key = format!("win:{name}");
            if seen.insert(key) {
                others.push(DiskInfo {
                    name,
                    kind: "Windows".to_string(),
                    total: row.total,
                    used: row.used,
                    temperature_c,
                });
            }
            continue;
        }

        // Other real block devices: separate partitions, USB disks, etc.
        if is_real_disk_device(&row.source) {
            if is_virtual_fstype(&row.fstype) || is_system_mountpoint(&row.mount) {
                continue;
            }
            if seen.insert(row.source.clone()) {
                others.push(DiskInfo {
                    name: row.mount.clone(),
                    kind: disk_kind(&row.source),
                    total: row.total,
                    used: row.used,
                    temperature_c,
                });
            }
            continue;
        }

        // External mounts under /mnt/*, /media/* or /<letter>.
        if is_external_mountpoint(&row.mount) && !is_virtual_fstype(&row.fstype) {
            if seen.insert(row.mount.clone()) {
                let kind = if row.fstype == "9p" || row.fstype == "drvfs" {
                    "Windows".to_string()
                } else {
                    "Disk".to_string()
                };
                others.push(DiskInfo {
                    name: row.mount.clone(),
                    kind,
                    total: row.total,
                    used: row.used,
                    temperature_c,
                });
            }
        }
    }

    match root {
        Some(root) => {
            let mut disks = vec![root];
            disks.extend(others);
            disks
        }
        None => others,
    }
}

/// Recognize Windows drive sources such as `C:`, `C:\` or `C:/`.
#[cfg(target_os = "linux")]
fn windows_drive_name(source: &str) -> Option<String> {
    let bytes = source.trim().as_bytes();
    if !(2..=3).contains(&bytes.len()) {
        return None;
    }
    if !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' {
        return None;
    }
    if bytes.len() == 3 && bytes[2] != b'\\' && bytes[2] != b'/' {
        return None;
    }
    Some(format!("{}:", (bytes[0] as char).to_ascii_uppercase()))
}

/// Mount points belonging to the OS itself, not user-visible disks.
#[cfg(target_os = "linux")]
fn is_system_mountpoint(mount: &str) -> bool {
    matches!(
        mount,
        "/proc"
            | "/sys"
            | "/dev"
            | "/run"
            | "/usr"
            | "/lib"
            | "/snap"
            | "/wslg"
            | "/var/lib/docker"
    ) || mount.starts_with("/proc/")
        || mount.starts_with("/sys/")
        || mount.starts_with("/dev/")
        || mount.starts_with("/run/")
        || mount.starts_with("/usr/")
        || mount.starts_with("/lib/")
        || mount.starts_with("/snap/")
        || mount.starts_with("/wslg/")
        || mount.starts_with("/var/lib/docker/")
}

/// Typical locations for removable or Windows drives.
#[cfg(target_os = "linux")]
fn is_external_mountpoint(mount: &str) -> bool {
    if mount.starts_with("/mnt/") || mount.starts_with("/media/") {
        return true;
    }
    let mut chars = mount.chars();
    matches!(
        (chars.next(), chars.next(), chars.next()),
        (Some('/'), Some(letter), None) if letter.is_ascii_alphabetic()
    )
}

#[cfg(target_os = "linux")]
fn is_real_disk_device(device: &str) -> bool {
    if !device.starts_with("/dev/") {
        return false;
    }
    let name = device.rsplit('/').next().unwrap_or("");
    !(name.starts_with("loop")
        || name.starts_with("ram")
        || name.starts_with("zram")
        || name.starts_with("sr")
        || name.starts_with("nbd"))
}

#[cfg(target_os = "linux")]
fn is_virtual_fstype(fstype: &str) -> bool {
    matches!(
        fstype,
        "tmpfs"
            | "devtmpfs"
            | "ramfs"
            | "squashfs"
            | "overlay"
            | "aufs"
            | "proc"
            | "sysfs"
            | "devpts"
            | "cgroup"
            | "cgroup2"
            | "pstore"
            | "efivarfs"
            | "tracefs"
            | "debugfs"
            | "securityfs"
            | "fusectl"
            | "configfs"
            | "mqueue"
            | "hugetlbfs"
            | "autofs"
            | "binfmt_misc"
            | "rpc_pipefs"
            | "nsfs"
            | "9p"
            | "v9fs"
    ) || fstype.starts_with("fuse.")
}

#[cfg(target_os = "linux")]
fn disk_kind(device: &str) -> String {
    let name = device.rsplit('/').next().unwrap_or(device);
    let base = base_block_name(name).unwrap_or_else(|| name.to_string());
    if device.starts_with("/dev/mapper/") || base.starts_with("dm-") || name.starts_with("dm-") {
        let slaves = format!("/sys/block/{base}/slaves");
        if let Ok(entries) = std::fs::read_dir(&slaves) {
            for entry in entries.flatten() {
                let slave = entry.file_name().to_string_lossy().into_owned();
                let kind = disk_kind(&format!("/dev/{slave}"));
                if kind != "Disk" {
                    return kind;
                }
            }
        }
        return "LVM".to_string();
    }
    if base.starts_with("nvme") {
        return "NVMe".to_string();
    }
    if base.starts_with("mmcblk") {
        return "eMMC".to_string();
    }
    let sys = format!("/sys/block/{base}");
    let model = read_trim(&format!("{sys}/device/model"))
        .unwrap_or_default()
        .to_lowercase();
    if model.contains("virtual") {
        return "Virtual".to_string();
    }
    match read_trim(&format!("{sys}/queue/rotational")).as_deref() {
        Some("1") => "HDD".to_string(),
        Some("0") => "SSD".to_string(),
        _ => {
            if model.contains("nvme") {
                "NVMe".to_string()
            } else {
                "Disk".to_string()
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn base_block_name(name: &str) -> Option<String> {
    let block = format!("/sys/class/block/{name}");
    let target = std::fs::read_link(&block).ok()?;
    if std::path::Path::new(&format!("{block}/partition")).exists() {
        target
            .parent()
            .and_then(|parent| parent.file_name())
            .map(|name| name.to_string_lossy().into_owned())
    } else {
        Some(name.to_string())
    }
}

// ---------------------------------------------------------------------------
// macOS
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
fn collect_macos(info: &mut SystemInfo) {
    info.os_id = "macos".to_string();
    info.os_like = vec!["macos".to_string()];
    info.os_edition =
        cmd_output("sw_vers", &["-productName"]).unwrap_or_else(|| "macOS".to_string());
    info.os_version = cmd_output("sw_vers", &["-productVersion"]);
    info.kernel = cmd_output("uname", &["-r"]).unwrap_or_else(|| "Unknown".to_string());
    info.cpu = macos_cpu();
    info.ram = macos_ram();
    info.gpus = macos_gpus();
    info.uptime_secs = macos_uptime();
    info.load5 = macos_loadavg();
    info.wsl = None;
    info.battery = battery_macos();
    info.disks = disks_macos();
}

#[cfg(target_os = "macos")]
fn macos_cpu() -> CpuInfo {
    let model = cmd_output("sysctl", &["-n", "machdep.cpu.brand_string"])
        .or_else(|| cmd_output("sysctl", &["-n", "hw.model"]))
        .unwrap_or_else(|| "Unknown".to_string());
    let parse = |key: &str| {
        cmd_output("sysctl", &["-n", key]).and_then(|value| value.trim().parse::<u64>().ok())
    };
    let cores = parse("hw.physicalcpu").filter(|count| *count > 0);
    let threads = parse("hw.logicalcpu")
        .or_else(|| parse("hw.ncpu"))
        .filter(|count| *count > 0);
    CpuInfo {
        model,
        cores,
        threads,
        temperature_c: None,
    }
}

#[cfg(target_os = "macos")]
fn macos_ram() -> Option<MemInfo> {
    let total: u64 = cmd_output("sysctl", &["-n", "hw.memsize"])?
        .trim()
        .parse()
        .ok()?;
    Some(MemInfo {
        total,
        available: macos_available_memory().map(|available| available.min(total)),
        usable: None,
    })
}

#[cfg(target_os = "macos")]
fn macos_available_memory() -> Option<u64> {
    let out = cmd_output("vm_stat", &[])?;

    let mut page_size: u64 = 4096;
    if let Some(idx) = out.find("page size of ") {
        let rest = &out[idx + "page size of ".len()..];
        if let Some(token) = rest.split_whitespace().next() {
            if let Ok(size) = token.parse::<u64>() {
                if size > 0 {
                    page_size = size;
                }
            }
        }
    }

    let mut pages: u64 = 0;
    let mut found = false;
    for line in out.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let Ok(count) = value.trim().trim_end_matches('.').parse::<u64>() else {
            continue;
        };
        if matches!(
            key.trim(),
            "Pages free" | "Pages inactive" | "Pages speculative"
        ) {
            pages = pages.saturating_add(count);
            found = true;
        }
    }

    if found {
        Some(pages.saturating_mul(page_size))
    } else {
        None
    }
}

#[cfg(target_os = "macos")]
fn macos_uptime() -> Option<u64> {
    let out = cmd_output("sysctl", &["-n", "kern.boottime"])?;
    let idx = out.find("sec = ")?;
    let rest = &out[idx + "sec = ".len()..];
    let boot_secs: u64 = rest
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(now.saturating_sub(boot_secs))
}

#[cfg(target_os = "macos")]
fn macos_loadavg() -> Option<f64> {
    let out = cmd_output("sysctl", &["-n", "vm.loadavg"])?;
    parse_macos_loadavg(&out)
}

#[cfg(any(target_os = "macos", test))]
fn parse_macos_loadavg(out: &str) -> Option<f64> {
    let value = out.split_whitespace().nth(1)?.replace(',', ".");
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
}

#[cfg(target_os = "macos")]
fn macos_gpus() -> Vec<Gpu> {
    let Some(out) = cmd_output("system_profiler", &["SPDisplaysDataType"]) else {
        return Vec::new();
    };

    let mut gpus: Vec<Gpu> = Vec::new();
    for line in out.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Chipset Model:") {
            let name = rest.trim();
            if !name.is_empty() {
                gpus.push(Gpu {
                    name: name.to_string(),
                    vram: Vram::Unknown,
                    driver: None,
                    temperature_c: None,
                });
            }
            continue;
        }
        let Some(gpu) = gpus.last_mut() else {
            continue;
        };
        if let Some(rest) = line.strip_prefix("VRAM (Total):") {
            if let Some(total) = parse_macos_vram(rest.trim()) {
                if matches!(gpu.vram, Vram::Unknown | Vram::TotalOnly { .. }) {
                    gpu.vram = Vram::TotalOnly { total };
                }
            }
        } else if let Some(rest) = line.strip_prefix("VRAM (Dynamic, Max):") {
            if let Some(total) = parse_macos_vram(rest.trim()) {
                if matches!(gpu.vram, Vram::Unknown) {
                    gpu.vram = Vram::TotalOnly { total };
                }
            }
        }
    }

    for gpu in &mut gpus {
        if matches!(gpu.vram, Vram::Unknown) && gpu.name.contains("Apple") {
            gpu.vram = Vram::Unified;
        }
    }

    let mut unique: Vec<Gpu> = Vec::new();
    for gpu in gpus {
        if !unique
            .iter()
            .any(|existing| existing.name.eq_ignore_ascii_case(&gpu.name))
        {
            unique.push(gpu);
        }
    }
    unique
}

#[cfg(target_os = "macos")]
fn parse_macos_vram(text: &str) -> Option<u64> {
    let mut parts = text.split_whitespace();
    let value: f64 = parts.next()?.parse().ok()?;
    let unit = parts.next()?.to_uppercase();
    let multiplier: f64 = match unit.as_str() {
        "GB" | "GIB" => 1024.0 * 1024.0 * 1024.0,
        "MB" | "MIB" => 1024.0 * 1024.0,
        "KB" | "KIB" => 1024.0,
        "TB" | "TIB" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    Some((value * multiplier) as u64)
}

#[cfg(target_os = "macos")]
fn battery_macos() -> Option<BatteryInfo> {
    let out = cmd_output("pmset", &["-g", "batt"])?;
    for line in out.lines() {
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        if fields.len() < 2 || !fields[1].eq_ignore_ascii_case("discharging") {
            continue;
        }
        let percent_text = fields[0].trim_end_matches('%');
        let percent_str = percent_text
            .rsplit(|c: char| !(c.is_ascii_digit() || c == '.'))
            .find(|part| !part.is_empty())?;
        let percent: f64 = percent_str.parse().ok()?;
        let time = fields.get(2).and_then(|field| parse_hms_remaining(field));
        return Some(BatteryInfo {
            percent: percent.clamp(0.0, 100.0),
            state: "Discharging".to_string(),
            time_remaining_secs: time,
        });
    }
    None
}

#[cfg(target_os = "macos")]
fn parse_hms_remaining(text: &str) -> Option<u64> {
    let token = text.split_whitespace().next()?;
    let (hours, minutes) = token.split_once(':')?;
    let hours: u64 = hours.parse().ok()?;
    let minutes: u64 = minutes.parse().ok()?;
    Some(hours * 3600 + minutes * 60)
}

#[cfg(target_os = "macos")]
fn disks_macos() -> Vec<DiskInfo> {
    let Some(out) = cmd_output("diskutil", &["info", "/"]) else {
        return df_root_macos()
            .map(|(total, used)| DiskInfo {
                name: "/ ".to_string(),
                kind: "Distro".to_string(),
                total,
                used,
                temperature_c: None,
            })
            .into_iter()
            .collect();
    };

    let total = diskutil_bytes(&out, "Container Total Space:");
    let free = diskutil_bytes(&out, "Container Free Space:");
    if let (Some(total), Some(free)) = (total, free) {
        if total > 0 {
            let free = free.min(total);
            return vec![DiskInfo {
                name: "/ ".to_string(),
                kind: "Distro".to_string(),
                total,
                used: total - free,
                temperature_c: None,
            }];
        }
    }

    df_root_macos()
        .map(|(total, used)| DiskInfo {
            name: "/ ".to_string(),
            kind: "Distro".to_string(),
            total,
            used,
            temperature_c: None,
        })
        .into_iter()
        .collect()
}

/// Fallback for macOS systems where `diskutil` does not report container space.
#[cfg(target_os = "macos")]
fn df_root_macos() -> Option<(u64, u64)> {
    let out = cmd_output("df", &["-P", "-k", "/"])?;
    let line = out.lines().nth(1)?;
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let total = tokens.get(1)?.parse::<u64>().ok()?.saturating_mul(1024);
    if total == 0 {
        return None;
    }
    let used = tokens
        .get(2)?
        .parse::<u64>()
        .ok()?
        .saturating_mul(1024)
        .min(total);
    Some((total, used))
}

#[cfg(target_os = "macos")]
fn diskutil_bytes(out: &str, label: &str) -> Option<u64> {
    for line in out.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix(label) else {
            continue;
        };
        let rest = rest.trim();
        if let (Some(start), Some(end)) = (rest.find('('), rest.find(" Bytes)")) {
            if end > start {
                let number = rest[start + 1..end].trim();
                if let Ok(bytes) = number.parse::<u64>() {
                    return Some(bytes);
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Other platforms
// ---------------------------------------------------------------------------

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn collect_other(info: &mut SystemInfo) {
    info.os_id = env::consts::OS.to_string();
    info.os_edition = env::consts::OS.to_string();
    info.os_version = None;
    info.kernel = cmd_output("uname", &["-r"]).unwrap_or_else(|| "Unknown".to_string());
    info.cpu = CpuInfo {
        model: "Unknown".to_string(),
        cores: None,
        threads: std::thread::available_parallelism()
            .ok()
            .map(|n| n.get() as u64),
        temperature_c: None,
    };
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn parses_os_release_quoted_fields() {
        let content = "NAME=\"Debian GNU/Linux\"\nID=debian\nVERSION_ID=\"13\"\n";
        assert_eq!(
            os_release_field(content, "NAME").as_deref(),
            Some("Debian GNU/Linux")
        );
        assert_eq!(os_release_field(content, "ID").as_deref(), Some("debian"));
        assert_eq!(
            os_release_field(content, "VERSION_ID").as_deref(),
            Some("13")
        );
    }

    #[test]
    fn parses_wsl_cli_output_localized() {
        let sample = concat!(
            "Versión de WSL: 3.0.5.0\n",
            "Versión de kernel: 6.18.58.1-1\n",
            "Versión de WSLg: 1.0.79\n",
            "Versión de Direct3D: 1.611.1-81528511\n",
            "Versión de Windows: 10.0.19045.6466\n"
        );
        let info = parse_wsl_cli_output(sample);
        assert_eq!(info.wsl_version.as_deref(), Some("3.0.5.0"));
        assert_eq!(info.wslg_version.as_deref(), Some("1.0.79"));
        assert_eq!(info.windows_version.as_deref(), Some("10.0.19045.6466"));
    }

    #[test]
    fn parses_nvidia_line_with_driver_and_cuda() {
        let gpu = parse_nvidia_line(
            "NVIDIA GeForce RTX 5060 Ti, 12565, 16311, 590.44.01, 76",
            Some("13.0"),
        )
        .expect("gpu");
        assert_eq!(gpu.name, "NVIDIA GeForce RTX 5060 Ti");
        assert_eq!(gpu.driver.as_deref(), Some("590.44.01 (CUDA 13.0)"));
        assert_eq!(gpu.temperature_c, Some(76.0));
        match gpu.vram {
            Vram::UsedTotal { used, total } => {
                assert_eq!(total, 16_311u64 * 1024 * 1024);
                assert_eq!(used, 12_565u64 * 1024 * 1024);
            }
            _ => panic!("expected used/total VRAM"),
        }
    }

    #[test]
    fn parses_millidegree_temperatures() {
        assert_eq!(parse_temp_millidegrees("55000"), Some(55.0));
        assert_eq!(parse_temp_millidegrees("0"), None);
        assert_eq!(parse_temp_millidegrees("abc"), None);
        assert_eq!(parse_temp_millidegrees("500000"), None);
    }

    #[test]
    fn parses_windows_gpu_line() {
        let gpu = parse_windows_gpu_line("AMD Radeon(TM) Graphics|31.0.101.4502").expect("gpu");
        assert_eq!(gpu.name, "AMD Radeon(TM) Graphics");
        assert_eq!(gpu.driver.as_deref(), Some("31.0.101.4502"));
        assert!(parse_windows_gpu_line("Microsoft Basic Render Driver|10.0").is_none());
    }

    #[test]
    fn host_ram_prefers_installed_memory() {
        let ram = host_ram_info(
            Some(64 * 1024 * 1024 * 1024),
            Some(67_028_840),
            Some(37_619_360),
        )
        .expect("ram");
        assert_eq!(ram.total, 64 * 1024 * 1024 * 1024);
        assert_eq!(ram.available, Some(37_619_360 * 1024));
        assert_eq!(ram.usable, None);

        let ram = host_ram_info(None, Some(4_000_000), None).expect("ram");
        assert_eq!(ram.total, 4_000_000 * 1024);
        assert_eq!(ram.available, None);
        assert_eq!(ram.usable, None);
        assert!(host_ram_info(None, None, None).is_none());
    }

    #[test]
    fn parses_wsl_host_temperatures() {
        let output = concat!(
            "temp|cpu|AMD Ryzen|Core (Tctl)|60.0\n",
            "temp|cpu|AMD Ryzen|Core (Tdie)|48,5\n",
            "temp|cpu|AMD Ryzen|Distance to TjMax|20.0\n",
            "temp|gpu|AMD Radeon|GPU Core|51.0\n",
            "temp|disk|WD Ext HDD 1021|Temperature|35.0\n",
            "drive|F:|WD Ext HDD 1021 USB Device\n"
        );
        let host = parse_host_temperature_output(output);
        assert_eq!(select_host_cpu_temperature(&host.cpu), Some(48.5));

        let mut gpus = vec![Gpu {
            name: "AMD Radeon".to_string(),
            vram: Vram::Unknown,
            driver: None,
            temperature_c: None,
        }];
        apply_host_gpu_temperatures(&mut gpus, &host);
        assert_eq!(gpus[0].temperature_c, Some(51.0));

        let mut disks = vec![DiskInfo {
            name: "F:".to_string(),
            kind: "Windows".to_string(),
            total: 100,
            used: 10,
            temperature_c: None,
        }];
        apply_host_disk_temperatures(&mut disks, &host);
        assert_eq!(disks[0].temperature_c, Some(35.0));
    }

    #[test]
    fn detects_wsl_generation_from_kernel() {
        assert_eq!(
            detect_wsl_generation("6.18.58.1-microsoft-standard-wsl2"),
            2
        );
        assert_eq!(detect_wsl_generation("4.19.128-microsoft-standard"), 2);
        assert_eq!(detect_wsl_generation("4.4.0-19041-microsoft"), 1);
    }

    #[test]
    fn parses_macos_loadavg_with_comma_decimal() {
        assert_eq!(parse_macos_loadavg("{ 1.25 2.50 3.75 }"), Some(2.5));
        assert_eq!(parse_macos_loadavg("{ 1,25 2,50 3,75 }"), Some(2.5));
    }

    #[test]
    fn applies_windows_disk_types_by_drive_letter() {
        let mut disks = vec![
            DiskInfo {
                name: "Distro".to_string(),
                kind: "Virtual".to_string(),
                total: 100,
                used: 10,
                temperature_c: None,
            },
            DiskInfo {
                name: "D:".to_string(),
                kind: "Windows".to_string(),
                total: 100,
                used: 10,
                temperature_c: None,
            },
        ];
        let types = vec![("D:".to_string(), "NVMe".to_string())];
        apply_windows_disk_types(&mut disks, &types);
        assert_eq!(disks[0].kind, "Virtual");
        assert_eq!(disks[1].kind, "NVMe");
    }
}
