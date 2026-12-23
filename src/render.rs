//! Layout and ANSI rendering for logos and system information.

use std::env::consts::ARCH;

use crate::info::{BatteryInfo, CpuInfo, DiskInfo, MemInfo, SystemInfo, Vram, WslInfo};
use crate::logos::{Logo, LogoArt};
use crate::util::{format_bytes, format_uptime};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
/// Green used for the filled part of memory meters.
const GREEN: &str = "\x1b[38;5;34m";
/// Gray used for dividers, tree glyphs and the available part of meters.
const GRAY: &str = "\x1b[38;5;240m";
/// Red used for the part of the RAM meter not usable by WSL.
const RED: &str = "\x1b[38;5;196m";

const TITLE: &str = "manzfetch";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SITE: &str = "manz.dev";

const METER_WIDTH: usize = 18;
const METER_SUBSTEPS: usize = 8;
/// Fractional block characters for the partially filled meter cell.
const METER_PARTIAL: [char; METER_SUBSTEPS] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];

struct Theme {
    enabled: bool,
    accent: u8,
}

impl Theme {
    fn new(enabled: bool, art: &LogoArt) -> Self {
        // First non-default color of the logo is used for the header and labels.
        let accent = art
            .colors
            .iter()
            .copied()
            .find(|&color| color != 0 && color != 7)
            .unwrap_or(4);
        Theme { enabled, accent }
    }

    fn plain(enabled: bool) -> Self {
        Theme { enabled, accent: 4 }
    }

    fn wrap(&self, code: &str, text: &str) -> String {
        if self.enabled {
            format!("{code}{text}{RESET}")
        } else {
            text.to_string()
        }
    }

    fn accent_bold(&self, text: &str) -> String {
        if self.enabled {
            format!("{BOLD}\x1b[{}m{text}{RESET}", sgr(self.accent))
        } else {
            text.to_string()
        }
    }

    fn bold(&self, text: &str) -> String {
        self.wrap(BOLD, text)
    }

    fn gray(&self, text: &str) -> String {
        self.wrap(GRAY, text)
    }

    fn green(&self, text: &str) -> String {
        self.wrap(GREEN, text)
    }

    fn red(&self, text: &str) -> String {
        self.wrap(RED, text)
    }
}

/// Convert a neofetch-style color number to the parameters of an ANSI SGR code.
///
/// 0-6 map to the standard colors, 7 to white, and anything above to a 256-color
/// palette index (matching neofetch's `color()` helper).
fn sgr(color: u8) -> String {
    match color {
        0..=6 => format!("3{color}"),
        7 => "37".to_string(),
        index => format!("38;5;{index}"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tier {
    VeryLimited, // F
    Limited,     // E
    Basic,       // D
    Medium,      // C
    Advanced,    // B
    HighEnd,     // A
    Top,         // S
}

impl Tier {
    fn letter(self) -> &'static str {
        match self {
            Tier::Top => "S",
            Tier::HighEnd => "A",
            Tier::Advanced => "B",
            Tier::Medium => "C",
            Tier::Basic => "D",
            Tier::Limited => "E",
            Tier::VeryLimited => "F",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Tier::Top => "Top",
            Tier::HighEnd => "High-end",
            Tier::Advanced => "Advanced",
            Tier::Medium => "Medium",
            Tier::Basic => "Basic",
            Tier::Limited => "Limited",
            Tier::VeryLimited => "Very limited",
        }
    }

    fn color(self) -> u8 {
        match self {
            Tier::Top => 201,
            Tier::HighEnd => 51,
            Tier::Advanced => 46,
            Tier::Medium => 148,
            Tier::Basic => 220,
            Tier::Limited => 208,
            Tier::VeryLimited => 196,
        }
    }
}

fn style_tier(text: &str, tier: Tier, theme: &Theme) -> String {
    if theme.enabled {
        format!("{BOLD}\x1b[38;5;{}m{text}{RESET}", tier.color())
    } else {
        text.to_string()
    }
}

/// Tier of the RAM alone, shown next to the RAM row.
fn ram_tier(ram: Option<&MemInfo>) -> Tier {
    const GB: f64 = 1_000_000_000.0;
    let Some(ram) = ram else {
        return Tier::VeryLimited;
    };
    let bytes = ram.total as f64;
    if bytes < 4.0 * GB {
        Tier::VeryLimited
    } else if bytes < 8.0 * GB {
        Tier::Limited
    } else if bytes < 16.0 * GB {
        Tier::Basic
    } else if bytes < 32.0 * GB {
        Tier::Medium
    } else if bytes <= 72.0 * GB {
        // 32 GB to 64 GB nominal (64 GB kits report around 64 GiB = 68.7 GB).
        Tier::HighEnd
    } else {
        Tier::Top
    }
}

fn gpu_tier_from_bytes(bytes: f64) -> Tier {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    if bytes < 2.0 * GIB {
        Tier::VeryLimited
    } else if bytes < 7.5 * GIB {
        Tier::Limited
    } else if bytes < 15.0 * GIB {
        Tier::Basic
    } else if bytes < 18.0 * GIB {
        Tier::Medium
    } else if bytes < 30.0 * GIB {
        Tier::Advanced
    } else if bytes <= 66.0 * GIB {
        Tier::HighEnd
    } else {
        Tier::Top
    }
}

/// Tier of one GPU's VRAM. Apple unified memory counts as VRAM using the
/// system RAM total.
fn gpu_tier(vram: &Vram, info: &SystemInfo) -> Tier {
    match vram {
        Vram::Unified => match info.ram.as_ref() {
            Some(ram) => gpu_tier_from_bytes(ram.total as f64),
            None => Tier::VeryLimited,
        },
        Vram::UsedTotal { total, .. } | Vram::TotalOnly { total } => {
            gpu_tier_from_bytes(*total as f64)
        }
        Vram::Shared | Vram::Unknown => Tier::VeryLimited,
    }
}

fn tier_badge(tier: Tier, theme: &Theme) -> String {
    let text = format!("[{} · {}]", tier.letter(), tier.name());
    style_tier(&text, tier, theme)
}

enum Row {
    Field {
        branch: bool,
        label: &'static str,
        value: String,
    },
    /// Free-form line rendered from the start of the information column.
    Line(String),
}

impl Row {
    fn main(label: &'static str, value: impl Into<String>) -> Self {
        Row::Field {
            branch: false,
            label,
            value: value.into(),
        }
    }

    fn branch(label: &'static str, value: impl Into<String>) -> Self {
        Row::Field {
            branch: true,
            label,
            value: value.into(),
        }
    }

    fn line(text: impl Into<String>) -> Self {
        Row::Line(text.into())
    }

    fn field_width(&self) -> Option<usize> {
        match self {
            Row::Field { branch, label, .. } => Some(if *branch {
                3 + label.len()
            } else {
                label.len()
            }),
            Row::Line(_) => None,
        }
    }
}

/// Available presentation modes, from widest to narrowest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Normal,
    Small,
    NoLogo,
    Compact,
}

const COMPACT_DEFAULT_WIDTH: usize = 40;

fn title_line(theme: &Theme) -> String {
    if theme.enabled {
        format!(
            "{} {} - {}",
            theme.accent_bold(TITLE),
            theme.gray(VERSION),
            theme.gray(SITE)
        )
    } else {
        format!("{TITLE} {VERSION} - {SITE}")
    }
}

fn output_width(output: &str) -> usize {
    output
        .lines()
        .map(visible_ansi_width)
        .max()
        .unwrap_or_default()
}

/// Pick the widest layout that fits in `width` columns, ending in compact mode.
pub fn choose_layout(info: &SystemInfo, logo: Option<&Logo>, color: bool, width: usize) -> Layout {
    if width == 0 {
        return Layout::Normal;
    }
    let fits =
        |layout: Layout| output_width(&render(info, logo, layout, color, Some(width))) <= width;
    if fits(Layout::Normal) {
        return Layout::Normal;
    }
    if logo.and_then(|logo| logo.small.as_ref()).is_some() && fits(Layout::Small) {
        return Layout::Small;
    }
    if fits(Layout::NoLogo) {
        return Layout::NoLogo;
    }
    Layout::Compact
}

/// Render the complete fetch output. `compact` ignores the logo and renders
/// every field as a single two-column table wrapped to the available width.
pub fn render(
    info: &SystemInfo,
    logo: Option<&Logo>,
    layout: Layout,
    color: bool,
    width: Option<usize>,
) -> String {
    if layout == Layout::Compact {
        return render_compact(
            info,
            &Theme::plain(color),
            width.unwrap_or(COMPACT_DEFAULT_WIDTH),
        );
    }

    let (theme, art) = match logo {
        Some(logo) if layout != Layout::NoLogo => {
            let art = if layout == Layout::Small {
                logo.small.as_ref().unwrap_or(&logo.full)
            } else {
                &logo.full
            };
            (Theme::new(color, art), Some(art))
        }
        _ => (Theme::plain(color), None),
    };

    let right = build_right(info, &theme);
    let mut out = String::new();

    let Some(art) = art else {
        for line in right {
            out.push_str(&line);
            out.push('\n');
        }
        return out;
    };

    let source_lines: Vec<&str> = art.art.lines().collect();
    let widths: Vec<usize> = source_lines
        .iter()
        .map(|line| visible_width(line))
        .collect();
    let left_width = widths.iter().copied().max().unwrap_or(0);

    let divider = theme.gray("│");
    let total_rows = source_lines.len().max(right.len());

    for row in 0..total_rows {
        if row < source_lines.len() {
            out.push_str(&render_art_line(source_lines[row], art.colors, color));
            let padding = left_width.saturating_sub(widths[row]);
            if padding > 0 {
                out.push_str(&" ".repeat(padding));
            }
        } else {
            out.push_str(&" ".repeat(left_width));
        }
        out.push_str("  ");
        out.push_str(&divider);
        if let Some(line) = right.get(row) {
            out.push_str("  ");
            out.push_str(line);
        }
        out.push('\n');
    }

    out
}

struct Fieldset {
    title: &'static str,
    rows: Vec<Row>,
}

fn build_right(info: &SystemInfo, theme: &Theme) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push(title_line(theme));
    lines.push(String::new());

    let fieldsets = build_fieldsets(info, theme);
    let label_width = fieldsets
        .iter()
        .flat_map(|fieldset| fieldset.rows.iter())
        .filter_map(Row::field_width)
        .max()
        .unwrap_or(0);

    let contents: Vec<Vec<String>> = fieldsets
        .iter()
        .map(|fieldset| {
            fieldset
                .rows
                .iter()
                .map(|row| render_row(row, label_width, theme))
                .collect::<Vec<String>>()
        })
        .collect();
    let content_width = contents
        .iter()
        .flatten()
        .map(|line| visible_ansi_width(line))
        .max()
        .unwrap_or(0);
    let inner_width = content_width.max(
        fieldsets
            .iter()
            .map(|fieldset| fieldset.title.chars().count() + 1)
            .max()
            .unwrap_or(0),
    );

    for (fieldset, content) in fieldsets.iter().zip(contents) {
        lines.extend(render_fieldset(fieldset, content, inner_width, theme));
    }

    lines
}

fn render_fieldset(
    fieldset: &Fieldset,
    content: Vec<String>,
    inner_width: usize,
    theme: &Theme,
) -> Vec<String> {
    let title_width = fieldset.title.chars().count();
    let tail_width = inner_width.saturating_sub(title_width + 1);
    let top = format!(
        "{}{}{}",
        theme.gray("╭─ "),
        theme.accent_bold(fieldset.title),
        theme.gray(&format!(" {}╮", "─".repeat(tail_width)))
    );
    let bottom = theme.gray(&format!("╰{}╯", "─".repeat(inner_width + 2)));

    let mut lines = Vec::with_capacity(content.len() + 2);
    lines.push(top);
    for line in content {
        let padding = " ".repeat(inner_width.saturating_sub(visible_ansi_width(&line)));
        lines.push(format!(
            "{} {line}{padding} {}",
            theme.gray("│"),
            theme.gray("│")
        ));
    }
    lines.push(bottom);
    lines
}

fn render_row(row: &Row, label_width: usize, theme: &Theme) -> String {
    match row {
        Row::Line(line) => line.clone(),
        Row::Field {
            branch,
            label,
            value,
        } => {
            let width = if *branch {
                3 + label.len()
            } else {
                label.len()
            };
            let padding = " ".repeat(label_width.saturating_sub(width));
            let label_cell = if *branch {
                format!(
                    "{}{}{}",
                    theme.gray("└─ "),
                    theme.accent_bold(label),
                    padding
                )
            } else {
                format!("{}{}", theme.accent_bold(label), padding)
            };
            if value.is_empty() {
                label_cell.trim_end().to_string()
            } else {
                format!("{label_cell}  {value}")
            }
        }
    }
}

fn disk_name_parts(disk: &DiskInfo, theme: &Theme) -> (String, String) {
    if disk.kind.is_empty() {
        (disk.name.clone(), disk.name.clone())
    } else {
        let tag = format!("[{}]", disk.kind);
        (
            format!("{} {}", disk.name, tag),
            format!("{} {}", disk.name, theme.gray(&tag)),
        )
    }
}

fn compact_disk_value(disk: &DiskInfo, theme: &Theme, name_width: usize) -> String {
    let percent = if disk.total == 0 {
        0.0
    } else {
        (disk.used.min(disk.total) as f64 / disk.total as f64 * 100.0).clamp(0.0, 100.0)
    };
    let (used_part, empty_part) = disk_meter_parts(disk.used, disk.total, DISK_METER_WIDTH);
    let meter = format!("{}{}", theme.green(&used_part), theme.gray(&empty_part));
    let (name_plain, name_styled) = disk_name_parts(disk, theme);
    let name_pad = " ".repeat(name_width.saturating_sub(name_plain.chars().count()));
    format!(
        "{name_styled}{name_pad}  {meter}  {}  {}{}",
        format_disk_pair(disk.used, disk.total),
        styled_disk_percent(percent, theme),
        temperature_suffix(disk.temperature_c)
    )
}

fn styled_disk_percent(percent: f64, theme: &Theme) -> String {
    let text = format!("{percent:>3.0}%");
    if percent > 95.0 {
        theme.red(&text)
    } else {
        theme.bold(&text)
    }
}

fn compact_rows(info: &SystemInfo, theme: &Theme) -> Vec<(&'static str, String)> {
    let mut rows = Vec::new();
    for fieldset in build_fieldsets(info, theme) {
        if fieldset.title == "Disks" {
            if info.disks.is_empty() {
                rows.push(("Disk", "Unknown".to_string()));
            } else {
                let wsl1 = matches!(&info.wsl, Some(wsl) if wsl.generation == 1);
                let name_width = info
                    .disks
                    .iter()
                    .map(|disk| disk_name_parts(disk, theme).0.chars().count())
                    .max()
                    .unwrap_or(0);
                for (index, disk) in info.disks.iter().enumerate() {
                    let mut value = compact_disk_value(disk, theme, name_width);
                    if index == 0 && wsl1 {
                        value.push_str(&format!("  {}", theme.red("⚠ WSL1")));
                    }
                    rows.push(("Disk", value));
                }
            }
        } else {
            for row in fieldset.rows {
                if let Row::Field { label, value, .. } = row {
                    rows.push((label, value));
                }
            }
        }
    }
    rows
}

fn render_compact(info: &SystemInfo, theme: &Theme, width: usize) -> String {
    let width = width.max(1);
    let mut out = String::new();
    for line in wrap_styled(&title_line(theme), width) {
        out.push_str(&line);
        out.push('\n');
    }

    let rows = compact_rows(info, theme);
    let label_width = rows
        .iter()
        .map(|(label, _)| label.chars().count())
        .max()
        .unwrap_or(0);
    let gap = 2;

    if width < label_width + gap + 8 {
        let indent = if width >= 2 { "  " } else { "" };
        let value_width = width.saturating_sub(indent.len()).max(1);
        for (label, value) in rows {
            out.push_str(&theme.accent_bold(label));
            out.push('\n');
            for line in wrap_styled(&value, value_width) {
                out.push_str(indent);
                out.push_str(&line);
                out.push('\n');
            }
        }
    } else {
        let value_width = width - label_width - gap;
        for (label, value) in rows {
            let label_cell = format!(
                "{}{}",
                theme.accent_bold(label),
                " ".repeat(label_width.saturating_sub(label.chars().count()))
            );
            for (index, line) in wrap_styled(&value, value_width).into_iter().enumerate() {
                if index == 0 {
                    out.push_str(&label_cell);
                    out.push_str("  ");
                } else {
                    out.push_str(&" ".repeat(label_width + gap));
                }
                out.push_str(&line);
                out.push('\n');
            }
        }
    }
    out
}

fn build_fieldsets(info: &SystemInfo, theme: &Theme) -> Vec<Fieldset> {
    vec![
        Fieldset {
            title: "System",
            rows: vec![
                Row::branch("User/Host", system_value(info)),
                Row::branch(
                    "Uptime",
                    info.uptime_secs
                        .map(format_uptime)
                        .unwrap_or_else(|| "Unknown".to_string()),
                ),
                Row::branch("Load 5m", load_value(info, theme)),
            ],
        },
        Fieldset {
            title: "OS",
            rows: os_rows(info, theme),
        },
        Fieldset {
            title: "Resources",
            rows: resource_rows(info, theme),
        },
        Fieldset {
            title: "Disks",
            rows: disk_rows(info, theme),
        },
    ]
}

fn os_rows(info: &SystemInfo, theme: &Theme) -> Vec<Row> {
    let mut rows = vec![Row::branch("Host", os_value(info, theme))];
    if let Some(wsl) = &info.wsl {
        rows.push(Row::branch("WSL", wsl_value(wsl)));
        rows.push(Row::branch("Distro", wsl.distro.clone()));
    }
    rows.push(Row::branch("Shell", info.shell.clone()));
    rows.push(Row::branch("Kernel", info.kernel.clone()));
    rows
}

fn resource_rows(info: &SystemInfo, theme: &Theme) -> Vec<Row> {
    let mut rows = Vec::new();
    let badged = |value: String, tier: Tier| format!("{value}  {}", tier_badge(tier, theme));

    rows.push(Row::main("CPU", cpu_value(&info.cpu)));
    rows.push(Row::main(
        "RAM",
        badged(
            ram_value(info.ram.as_ref(), theme),
            ram_tier(info.ram.as_ref()),
        ),
    ));

    if info.gpus.is_empty() {
        rows.push(Row::main("GPU", "Unknown"));
        rows.push(Row::branch(
            "VRAM",
            badged("Unknown".to_string(), Tier::VeryLimited),
        ));
    } else {
        for gpu in &info.gpus {
            rows.push(Row::main(
                "GPU",
                with_temperature(gpu.name.clone(), gpu.temperature_c),
            ));
            if let Some(driver) = &gpu.driver {
                rows.push(Row::branch("Driver", driver.clone()));
            }
            rows.push(Row::branch(
                "VRAM",
                badged(vram_value(&gpu.vram, theme), gpu_tier(&gpu.vram, info)),
            ));
        }
    }

    if let Some(battery) = &info.battery {
        rows.push(Row::main("Battery", battery_value(battery, theme)));
    }

    rows
}

fn disk_rows(info: &SystemInfo, theme: &Theme) -> Vec<Row> {
    if info.disks.is_empty() {
        return vec![Row::line("Unknown")];
    }
    let wsl1 = matches!(&info.wsl, Some(wsl) if wsl.generation == 1);
    disk_table(&info.disks, theme, wsl1)
        .into_iter()
        .map(|line| Row::line(line))
        .collect()
}

/// System value: plain `user@host` in the terminal's default (white) color.
fn system_value(info: &SystemInfo) -> String {
    format!("{}@{}", info.user, info.hostname)
}

fn os_value(info: &SystemInfo, theme: &Theme) -> String {
    let os_text = match &info.os_version {
        Some(version) if !version.is_empty() => format!("{} ({version})", info.os_edition),
        _ => info.os_edition.clone(),
    };
    format!("{os_text} {} {}", theme.gray("·"), ARCH)
}

fn wsl_value(wsl: &WslInfo) -> String {
    let version = wsl.version.clone().unwrap_or_else(|| "Unknown".to_string());
    match &wsl.wslg_version {
        Some(wslg) => format!("{version} (WSLg {wslg})"),
        None => version,
    }
}

/// Emoji + temperature suffix used in CPU, GPU and disk rows.
fn temperature_suffix(temperature_c: Option<f64>) -> String {
    temperature_c
        .filter(|temperature| temperature.is_finite())
        .map(|temperature| format!("  🌡 {temperature:.0}°C"))
        .unwrap_or_default()
}

fn with_temperature(value: String, temperature_c: Option<f64>) -> String {
    format!("{value}{}", temperature_suffix(temperature_c))
}

/// CPU model with cores/threads appended at the end of the same value.
fn cpu_value(cpu: &CpuInfo) -> String {
    let cores = cpu.cores.map(|cores| {
        if cores == 1 {
            "1 core".to_string()
        } else {
            format!("{cores} cores")
        }
    });
    let threads = cpu.threads.map(|threads| {
        if threads == 1 {
            "1 thread".to_string()
        } else {
            format!("{threads} threads")
        }
    });
    let details = match (cores, threads) {
        (Some(cores), Some(threads)) => format!("{cores} / {threads}"),
        (Some(cores), None) => cores,
        (None, Some(threads)) => threads,
        (None, None) => String::new(),
    };
    let value = if details.is_empty() {
        cpu.model.clone()
    } else {
        format!("{} ({details})", cpu.model)
    };
    with_temperature(value, cpu.temperature_c)
}

fn ram_value(ram: Option<&MemInfo>, theme: &Theme) -> String {
    let Some(ram) = ram else {
        return "Unknown".to_string();
    };
    match ram.available {
        Some(available) => {
            let available = available.min(ram.total);
            let used = ram.total.saturating_sub(available);
            meter_line_with_usable(used, ram.total, ram.usable, theme)
        }
        None => format!("{} (usage unavailable)", format_bytes(ram.total)),
    }
}

fn vram_value(vram: &Vram, theme: &Theme) -> String {
    match vram {
        Vram::UsedTotal { used, total } => meter_line((*used).min(*total), *total, theme),
        Vram::TotalOnly { total } => {
            format!("{} (usage unavailable)", format_bytes(*total))
        }
        Vram::Shared => "Shared system memory".to_string(),
        Vram::Unified => "Unified memory (shared)".to_string(),
        Vram::Unknown => "Unknown".to_string(),
    }
}

/// Build one memory line: colored meter, percentage, used and total.
fn meter_line(used: u64, total: u64, theme: &Theme) -> String {
    meter_line_with_usable(used, total, None, theme)
}

fn meter_line_with_usable(used: u64, total: u64, usable: Option<u64>, theme: &Theme) -> String {
    let used = if total == 0 { 0 } else { used.min(total) };
    let percent = if total == 0 {
        0.0
    } else {
        used as f64 * 100.0 / total as f64
    };
    format!(
        "{}  {}  {}",
        render_meter_with_usable(used, total, usable, theme),
        theme.bold(&format!("{:>5.1}%", percent)),
        format_memory_pair(used, total)
    )
}

/// Format used and total memory in the same unit with one fixed decimal,
/// e.g. `40.0/64.0 GiB`.
fn format_memory_pair(used: u64, total: u64) -> String {
    format_pair(used, total, 1, false)
}

/// Disk usage pair with two fixed decimals, e.g. `930.90/1000.00 GiB`.
fn format_disk_pair(used: u64, total: u64) -> String {
    format_pair(used, total, 2, false)
}

fn format_pair(used: u64, total: u64, max_decimals: usize, trim_zeros: bool) -> String {
    const KIB: f64 = 1024.0;
    const GIB: f64 = KIB * KIB * KIB;
    fn format_amount(value: f64, decimals: usize, trim_zeros: bool) -> String {
        let text = format!("{value:.decimals$}");
        if trim_zeros && text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        }
    }
    let total_f = total as f64;
    let used_f = used as f64;
    let (divisor, unit, decimals) = if total_f >= GIB * KIB {
        (GIB * KIB, "TiB", max_decimals)
    } else if total_f >= GIB {
        (GIB, "GiB", max_decimals)
    } else if total_f >= KIB * KIB {
        (KIB * KIB, "MiB", max_decimals)
    } else if total_f >= KIB {
        (KIB, "KiB", max_decimals)
    } else {
        (1.0, "B", max_decimals)
    };
    format!(
        "{}/{} {unit}",
        format_amount(used_f / divisor, decimals, trim_zeros),
        format_amount(total_f / divisor, decimals, trim_zeros)
    )
}

fn battery_value(battery: &BatteryInfo, theme: &Theme) -> String {
    let percent = battery.percent.clamp(0.0, 100.0);
    let meter = render_meter_fraction(percent / 100.0, theme);
    let detail = match battery.time_remaining_secs {
        Some(seconds) => format!("{} · {} remaining", battery.state, format_uptime(seconds)),
        None => format!("{} · remaining time unknown", battery.state),
    };
    format!(
        "{meter}  {}  {detail}",
        theme.bold(&format!("{percent:>3.0}%"))
    )
}

const DISK_METER_WIDTH: usize = 8;

/// Full-cell disk meter: green for used cells and gray for available cells.
/// It always renders exactly `width` characters; if usage is below 100% at
/// least one gray cell stays visible.
fn disk_meter_parts(used: u64, total: u64, width: usize) -> (String, String) {
    let fraction = meter_fraction(used, total);
    let mut used_cells = ((fraction * width as f64).round() as usize).min(width);
    if fraction < 1.0 && used_cells == width {
        used_cells = width.saturating_sub(1);
    }
    (
        "█".repeat(used_cells),
        "░".repeat(width.saturating_sub(used_cells)),
    )
}

const DISK_GRID_WIDTH: usize = 76;
const DISK_GRID_GAP: usize = 3; // visible width of the " │ " separator

/// Render disks as aligned columns. The distro disk (first) keeps its own
/// full row with `└─`; the remaining disks are packed into a compact grid of
/// aligned cells (name/type, fixed-width meter, total and percentage).
fn disk_table(disks: &[DiskInfo], theme: &Theme, wsl1: bool) -> Vec<String> {
    struct Entry {
        name_plain: String,
        name_styled: String,
        meter_styled: String,
        usage: String,
        pct_styled: String,
        temp_plain: Option<String>,
    }

    fn make_entry(disk: &DiskInfo, theme: &Theme) -> Entry {
        let percent = if disk.total == 0 {
            0.0
        } else {
            (disk.used.min(disk.total) as f64 / disk.total as f64 * 100.0).clamp(0.0, 100.0)
        };
        let (used_part, empty_part) = disk_meter_parts(disk.used, disk.total, DISK_METER_WIDTH);
        let meter_styled = format!("{}{}", theme.green(&used_part), theme.gray(&empty_part));
        let (name_plain, name_styled) = disk_name_parts(disk, theme);
        Entry {
            name_plain,
            name_styled,
            meter_styled,
            usage: format_disk_pair(disk.used, disk.total),
            pct_styled: styled_disk_percent(percent, theme),
            temp_plain: disk
                .temperature_c
                .filter(|temperature| temperature.is_finite())
                .map(|temperature| format!("🌡 {temperature:.0}°C")),
        }
    }

    let entries: Vec<Entry> = disks.iter().map(|disk| make_entry(disk, theme)).collect();
    let Some((distro, rest)) = entries.split_first() else {
        return Vec::new();
    };

    let all_name_width = entries
        .iter()
        .map(|entry| entry.name_plain.chars().count())
        .max()
        .unwrap_or(0);
    let all_total_width = entries
        .iter()
        .map(|entry| entry.usage.chars().count())
        .max()
        .unwrap_or(0);
    let temp_width = entries
        .iter()
        .filter_map(|entry| entry.temp_plain.as_ref())
        .map(|temp| temp.chars().count())
        .max()
        .unwrap_or(0);
    let temp_column = |entry: &Entry| {
        if temp_width == 0 {
            String::new()
        } else {
            format!(
                "  {:>width$}",
                entry.temp_plain.as_deref().unwrap_or(""),
                width = temp_width
            )
        }
    };

    // Distro row: same layout as before (its own row with └─).
    let distro_label = format!("{}{}", theme.gray("└─ "), distro.name_styled);
    let distro_pad = " ".repeat(all_name_width.saturating_sub(distro.name_plain.chars().count()));
    let distro_total = format!("{:>width$}", distro.usage, width = all_total_width);
    let distro_temp = temp_column(distro);
    let wsl1_warning = if wsl1 {
        format!("  {}", theme.red("⚠ WSL1"))
    } else {
        String::new()
    };
    let mut lines = vec![format!(
        "{distro_label}{distro_pad}  {}  {distro_total}  {}{distro_temp}{wsl1_warning}",
        distro.meter_styled, distro.pct_styled
    )];

    if rest.is_empty() {
        return lines;
    }

    // Remaining disks in a compact, aligned grid. Column widths are shared
    // with the first row so every meter starts at the same column.
    let name_width = all_name_width;
    let total_width = all_total_width;
    let temp_column_width = if temp_width > 0 { 2 + temp_width } else { 0 };
    let cell_width =
        name_width + 2 + DISK_METER_WIDTH + 2 + total_width + 2 + 4 + temp_column_width;
    let columns = ((DISK_GRID_WIDTH + DISK_GRID_GAP) / (cell_width + DISK_GRID_GAP))
        .max(1)
        .min(rest.len());

    let cells: Vec<String> = rest
        .iter()
        .map(|entry| {
            let name_pad = " ".repeat(name_width.saturating_sub(entry.name_plain.chars().count()));
            let total_cell = format!("{:>width$}", entry.usage, width = total_width);
            let temp_cell = temp_column(entry);
            format!(
                "{}{}  {}  {}  {}{temp_cell}",
                entry.name_styled, name_pad, entry.meter_styled, total_cell, entry.pct_styled
            )
        })
        .collect();

    let separator = format!(" {} ", theme.gray("│"));
    for chunk in cells.chunks(columns) {
        lines.push(format!("   {}", chunk.join(separator.as_str())));
    }
    lines
}

fn load_value(info: &SystemInfo, theme: &Theme) -> String {
    let Some(load5) = info.load5 else {
        return "Unknown".to_string();
    };
    let threads = info.cpu.threads.filter(|count| *count > 0).unwrap_or(1) as f64;
    let percent = (load5 / threads * 100.0).max(0.0);
    let meter = render_meter_fraction((percent / 100.0).clamp(0.0, 1.0), theme);
    format!("{meter}  {}", theme.bold(&format!("{percent:>4.0}%")))
}

/// Green (filled) and gray (empty) parts of a meter for a given fraction.
fn meter_parts(fraction: f64, width: usize) -> (String, String) {
    let fraction = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };

    let steps = width * METER_SUBSTEPS;
    let filled = ((fraction * steps as f64).round() as usize).min(steps);
    let full_cells = filled / METER_SUBSTEPS;
    let remainder = filled % METER_SUBSTEPS;

    let mut used_part = String::new();
    for _ in 0..full_cells {
        used_part.push('█');
    }
    if remainder > 0 {
        used_part.push(METER_PARTIAL[remainder]);
    }

    let used_cells = full_cells + usize::from(remainder > 0);
    let empty_part = "░".repeat(width.saturating_sub(used_cells));
    (used_part, empty_part)
}

fn meter_fraction(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        used.min(total) as f64 / total as f64
    }
}

/// Render a horizontal meter: green for used, gray for available.
fn render_meter(used: u64, total: u64, theme: &Theme) -> String {
    render_meter_fraction_width(meter_fraction(used, total), METER_WIDTH, theme)
}

/// Render a meter with an extra ceiling for usable memory (WSL guest RAM):
/// green for used, gray for available within the ceiling and red for the
/// background beyond it.
fn render_meter_with_usable(used: u64, total: u64, usable: Option<u64>, theme: &Theme) -> String {
    let used = if total == 0 { 0 } else { used.min(total) };
    let Some(usable) = usable
        .map(|limit| limit.min(total))
        .filter(|limit| *limit < total)
    else {
        return render_meter(used, total, theme);
    };
    let (used_part, _) = meter_parts(meter_fraction(used, total), METER_WIDTH);
    let green_cells = used_part.chars().count();
    let usable_cells =
        ((usable as f64 / total as f64 * METER_WIDTH as f64).round() as usize).min(METER_WIDTH);
    let gray_cells = usable_cells.saturating_sub(green_cells);
    let red_cells = METER_WIDTH.saturating_sub(green_cells + gray_cells);
    format!(
        "{}{}{}",
        theme.green(&used_part),
        theme.gray(&"░".repeat(gray_cells)),
        theme.red(&"░".repeat(red_cells))
    )
}

fn render_meter_fraction(fraction: f64, theme: &Theme) -> String {
    render_meter_fraction_width(fraction, METER_WIDTH, theme)
}

fn render_meter_fraction_width(fraction: f64, width: usize, theme: &Theme) -> String {
    let (used_part, empty_part) = meter_parts(fraction, width);
    format!("{}{}", theme.green(&used_part), theme.gray(&empty_part))
}

/// Render one line of ASCII art, resolving `${cN}` color placeholders.
fn render_art_line(line: &str, colors: &[u8], enabled: bool) -> String {
    let mut out = String::new();
    if enabled {
        out.push_str(BOLD);
    }

    let bytes = line.as_bytes();
    let mut i = 0;
    while i < line.len() {
        if let Some((end, index)) = placeholder_at(line, bytes, i) {
            if let Some(&color) = colors.get(index - 1) {
                if enabled {
                    out.push_str(&format!("\x1b[{}m", sgr(color)));
                }
                i = end;
                continue;
            }
        }
        let ch = line[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    if enabled {
        out.push_str(RESET);
    }
    out
}

/// Count visible characters in an art line, ignoring color placeholders.
fn visible_width(line: &str) -> usize {
    let bytes = line.as_bytes();
    let mut width = 0;
    let mut i = 0;
    while i < line.len() {
        if let Some((end, _)) = placeholder_at(line, bytes, i) {
            i = end;
            continue;
        }
        let ch = line[i..].chars().next().unwrap();
        width += 1;
        i += ch.len_utf8();
    }
    width
}

/// Split styled text into characters carrying the active ANSI SGR state.
fn styled_glyphs(text: &str) -> Vec<(char, String)> {
    let mut glyphs = Vec::new();
    let mut active = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' && chars.peek() == Some(&'[') {
            let mut sequence = String::from("\x1b[");
            chars.next();
            for next in chars.by_ref() {
                sequence.push(next);
                if ('\x40'..='\x7e').contains(&next) {
                    break;
                }
            }
            if sequence == RESET {
                active.clear();
            } else {
                active.push_str(&sequence);
            }
            continue;
        }
        glyphs.push((ch, active.clone()));
    }
    glyphs
}

fn render_styled_glyphs(glyphs: &[(char, String)]) -> String {
    let mut out = String::new();
    let mut current = "";
    for (ch, active) in glyphs {
        if active.as_str() != current {
            if !current.is_empty() {
                out.push_str(RESET);
            }
            if !active.is_empty() {
                out.push_str(active);
            }
            current = active.as_str();
        }
        out.push(*ch);
    }
    if !current.is_empty() {
        out.push_str(RESET);
    }
    out
}

/// Word-wrap styled text to at most `width` visible characters per line,
/// keeping ANSI styles active across line breaks.
fn wrap_styled(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let glyphs = styled_glyphs(text);
    if glyphs.is_empty() {
        return vec![String::new()];
    }

    let mut lines = Vec::new();
    let mut start = 0;
    while start < glyphs.len() {
        while start < glyphs.len() && glyphs[start].0 == ' ' {
            start += 1;
        }
        if start >= glyphs.len() {
            break;
        }
        let max_end = (start + width).min(glyphs.len());
        if max_end == glyphs.len() {
            lines.push(render_styled_glyphs(&glyphs[start..]));
            break;
        }
        let mut end = max_end;
        if let Some(space) = (start..max_end).rev().find(|&index| glyphs[index].0 == ' ') {
            if space > start {
                end = space;
            }
        }
        lines.push(render_styled_glyphs(&glyphs[start..end]));
        start = end;
    }

    if lines.is_empty() {
        vec![String::new()]
    } else {
        lines
    }
}

/// Count visible characters in a rendered (ANSI-colored) line.
fn visible_ansi_width(text: &str) -> usize {
    let mut width = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if ('\x40'..='\x7e').contains(&next) {
                        break;
                    }
                }
            }
            continue;
        }
        width += 1;
    }
    width
}

/// If a valid `${cN}` placeholder starts at byte offset `i`, return its end
/// offset and the 1-based color index.
fn placeholder_at(line: &str, bytes: &[u8], i: usize) -> Option<(usize, usize)> {
    if bytes.get(i) != Some(&b'$')
        || bytes.get(i + 1) != Some(&b'{')
        || bytes.get(i + 2) != Some(&b'c')
    {
        return None;
    }
    let relative_end = line.get(i + 3..)?.find('}')?;
    let digits = &line[i + 3..i + 3 + relative_end];
    let index = digits.parse::<usize>().ok()?;
    if index == 0 {
        return None;
    }
    Some((i + 3 + relative_end + 1, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain_theme() -> Theme {
        Theme {
            enabled: false,
            accent: 4,
        }
    }

    #[test]
    fn meter_width_is_stable() {
        let theme = plain_theme();
        for (used, total) in [(0, 100), (1, 3), (50, 100), (100, 100), (0, 0)] {
            let bar = render_meter(used, total, &theme);
            assert_eq!(bar.chars().count(), METER_WIDTH);
        }
    }

    #[test]
    fn meter_marks_full_and_empty() {
        let theme = plain_theme();
        assert_eq!(render_meter(0, 100, &theme), "░".repeat(METER_WIDTH));
        assert_eq!(render_meter(100, 100, &theme), "█".repeat(METER_WIDTH));
    }

    #[test]
    fn ram_meter_marks_wsl_unusable_part_red() {
        let theme = plain_theme();
        let bar = render_meter_with_usable(30, 100, Some(50), &theme);
        assert_eq!(bar.chars().count(), METER_WIDTH);
        assert_eq!(bar, format!("█████▍{}", "░".repeat(12)));

        let bar = render_meter_with_usable(80, 100, Some(50), &theme);
        assert_eq!(bar.chars().count(), METER_WIDTH);
        assert_eq!(bar.matches('░').count(), 3);

        let theme = Theme {
            enabled: true,
            accent: 4,
        };
        let bar = render_meter_with_usable(30, 100, Some(50), &theme);
        assert!(bar.contains("\x1b[38;5;34m█████▍\x1b[0m"));
        assert!(bar.contains("\x1b[38;5;240m░░░\x1b[0m"));
        assert!(bar.contains("\x1b[38;5;196m░░░░░░░░░\x1b[0m"));
    }

    #[test]
    fn meter_line_clamps_used() {
        let theme = plain_theme();
        let line = meter_line(200, 100, &theme);
        assert!(line.contains("100.0%"));
    }

    #[test]
    fn meter_line_omits_available() {
        let theme = plain_theme();
        let line = meter_line(30, 100, &theme);
        assert!(!line.contains("available"));
        assert!(line.contains("30.0%"));
        assert!(line.contains("30/100 B"));
    }

    #[test]
    fn memory_pair_uses_single_unit() {
        let gib = 1024u64 * 1024 * 1024;
        assert_eq!(format_memory_pair(40 * gib, 64 * gib), "40.0/64.0 GiB");
        assert_eq!(format_memory_pair(0, 16 * gib), "0.0/16.0 GiB");
        assert_eq!(
            format_memory_pair(gib * 12 + gib * 3 / 4, gib * 16),
            "12.8/16.0 GiB"
        );
        assert_eq!(format_memory_pair(1024, 2048), "1.0/2.0 KiB");
        assert_eq!(format_disk_pair(2 * gib, 4 * gib), "2.00/4.00 GiB");
        assert_eq!(format_disk_pair(gib, 2 * gib), "1.00/2.00 GiB");
    }

    #[test]
    fn cpu_includes_cores_and_threads() {
        let cpu = CpuInfo {
            model: "CPU".to_string(),
            cores: Some(8),
            threads: Some(16),
            temperature_c: None,
        };
        assert_eq!(cpu_value(&cpu), "CPU (8 cores / 16 threads)");

        let cpu = CpuInfo {
            model: "CPU".to_string(),
            cores: Some(8),
            threads: Some(16),
            temperature_c: Some(54.6),
        };
        assert_eq!(cpu_value(&cpu), "CPU (8 cores / 16 threads)  🌡 55°C");
    }

    #[test]
    fn visible_width_ignores_ansi() {
        assert_eq!(visible_ansi_width("\x1b[1m\x1b[38;5;34mhola\x1b[0m"), 4);
        assert_eq!(visible_ansi_width("╭─ System ─╮"), 12);
    }

    #[test]
    fn tier_levels_for_gpu_and_ram() {
        let gib = 1024u64 * 1024 * 1024;
        let gb = 1_000_000_000u64;
        let ram = |total: u64| MemInfo {
            total,
            available: None,
            usable: None,
        };

        assert_eq!(gpu_tier_from_bytes(gib as f64), Tier::VeryLimited);
        assert_eq!(gpu_tier_from_bytes((4 * gib) as f64), Tier::Limited);
        assert_eq!(gpu_tier_from_bytes((8 * gib) as f64), Tier::Basic);
        assert_eq!(
            gpu_tier_from_bytes((16 * gib - 100 * 1024 * 1024) as f64),
            Tier::Medium
        );
        assert_eq!(gpu_tier_from_bytes((24 * gib) as f64), Tier::Advanced);
        assert_eq!(gpu_tier_from_bytes((32 * gib) as f64), Tier::HighEnd);
        assert_eq!(gpu_tier_from_bytes((64 * gib) as f64), Tier::HighEnd);
        assert_eq!(gpu_tier_from_bytes((80 * gib) as f64), Tier::Top);

        assert_eq!(ram_tier(Some(&ram(3 * gb))), Tier::VeryLimited);
        assert_eq!(ram_tier(Some(&ram(8 * gb))), Tier::Basic);
        assert_eq!(ram_tier(Some(&ram(16 * gb))), Tier::Medium);
        assert_eq!(ram_tier(Some(&ram(32 * gb))), Tier::HighEnd);
        assert_eq!(ram_tier(Some(&ram(64 * gb))), Tier::HighEnd);
        assert_eq!(ram_tier(Some(&ram(96 * gb))), Tier::Top);
        assert_eq!(ram_tier(None), Tier::VeryLimited);

        assert_eq!(Tier::Top.letter(), "S");
        assert_eq!(Tier::HighEnd.letter(), "A");
        assert_eq!(Tier::Advanced.letter(), "B");
        assert_eq!(Tier::Medium.letter(), "C");
        assert_eq!(Tier::Basic.letter(), "D");
        assert_eq!(Tier::Limited.letter(), "E");
        assert_eq!(Tier::VeryLimited.letter(), "F");
    }

    #[test]
    fn disk_table_uses_aligned_columns() {
        let theme = plain_theme();
        let gib = 1024u64 * 1024 * 1024;
        let disk = |name: &str, kind: &str, total: u64, used: u64| DiskInfo {
            name: name.to_string(),
            kind: kind.to_string(),
            total: total * gib,
            used: used * gib,
            temperature_c: None,
        };
        let disks = vec![
            disk("/ ", "Distro", 2, 1),
            disk("C:", "NVMe", 2, 1),
            disk("D:", "NVMe", 2, 1),
            disk("E:", "HDD", 2, 1),
            disk("F:", "SSD", 2, 1),
        ];
        let lines = disk_table(&disks, &theme, false);
        assert_eq!(lines.len(), 5);
        assert!(lines[0].starts_with("└─ /  [Distro]  "));
        assert!(lines[0].contains("1.00/2.00 GiB"));

        let meter_positions = |line: &str| -> Vec<usize> {
            let chars: Vec<char> = line.chars().collect();
            let mut positions = Vec::new();
            let mut i = 0;
            while i < chars.len() {
                if chars[i] == '█' || chars[i] == '░' {
                    positions.push(i);
                    while i < chars.len() && (chars[i] == '█' || chars[i] == '░') {
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            }
            positions
        };

        for line in &lines {
            assert_eq!(meter_positions(line), vec![16]);
        }
        assert!(lines[0].contains("████░░░░"));
        for line in &lines[1..] {
            assert!(line.starts_with("   "));
        }
        assert!(lines[1].contains("C:") && lines[1].contains("[NVMe]"));
        assert!(lines[2].contains("D:") && lines[2].contains("[NVMe]"));
        assert!(lines[3].contains("E:") && lines[3].contains("[HDD]"));
        assert!(lines[4].contains("F:") && lines[4].contains("[SSD]"));
    }

    #[test]
    fn disk_percent_turns_red_above_95() {
        let theme = plain_theme();
        assert_eq!(styled_disk_percent(95.0, &theme), " 95%");
        assert_eq!(styled_disk_percent(96.0, &theme), " 96%");
        let color_theme = Theme {
            enabled: true,
            accent: 4,
        };
        assert!(!styled_disk_percent(95.0, &color_theme).contains(RED));
        assert!(styled_disk_percent(96.0, &color_theme).contains(RED));
    }

    #[test]
    fn disk_table_shows_temperatures() {
        let theme = plain_theme();
        let gib = 1024u64 * 1024 * 1024;
        let disks = vec![
            DiskInfo {
                name: "/ ".to_string(),
                kind: "Distro".to_string(),
                total: 1000 * gib,
                used: 500 * gib,
                temperature_c: Some(42.0),
            },
            DiskInfo {
                name: "C:".to_string(),
                kind: "NVMe".to_string(),
                total: 2000 * gib,
                used: 1000 * gib,
                temperature_c: Some(38.0),
            },
        ];
        let lines = disk_table(&disks, &theme, false);
        assert!(lines[0].contains("🌡 42°C"));
        assert!(lines[1].contains("🌡 38°C"));
    }

    fn sample_info() -> SystemInfo {
        let gib = 1024u64 * 1024 * 1024;
        SystemInfo {
            user: "manz".to_string(),
            hostname: "DESKTOP-XXXX".to_string(),
            os_edition: "Windows 10 Pro N".to_string(),
            os_version: Some("10.0.19045.6466".to_string()),
            os_id: "debian".to_string(),
            os_like: vec!["debian".to_string()],
            wsl: Some(WslInfo {
                version: Some("3.0.5.0".to_string()),
                wslg_version: Some("1.0.79".to_string()),
                distro: "Debian GNU/Linux 13 (trixie)".to_string(),
                generation: 2,
            }),
            cpu: CpuInfo {
                model: "AMD Ryzen 7 5800X 8-Core Processor".to_string(),
                cores: Some(8),
                threads: Some(16),
                temperature_c: Some(55.4),
            },
            ram: Some(MemInfo {
                total: 64 * gib,
                available: Some(40 * gib),
                usable: Some(32 * gib),
            }),
            gpus: vec![Gpu {
                name: "NVIDIA GeForce RTX 5060 Ti".to_string(),
                vram: Vram::UsedTotal {
                    used: 12 * gib,
                    total: 16 * gib,
                },
                driver: Some("621.14 (CUDA 13.5)".to_string()),
                temperature_c: Some(76.0),
            }],
            kernel: "6.18.58.1-microsoft-standard-WSL2".to_string(),
            uptime_secs: Some(240),
            load5: Some(0.5),
            shell: "fish 4.0.2".to_string(),
            battery: None,
            disks: vec![
                DiskInfo {
                    name: "/ ".to_string(),
                    kind: "Distro".to_string(),
                    total: 1000 * gib,
                    used: 920 * gib,
                    temperature_c: None,
                },
                DiskInfo {
                    name: "C:".to_string(),
                    kind: "NVMe".to_string(),
                    total: 1000 * gib,
                    used: 990 * gib,
                    temperature_c: Some(42.0),
                },
            ],
        }
    }

    #[test]
    fn wrap_styled_preserves_ansi_across_lines() {
        let theme = Theme {
            enabled: true,
            accent: 4,
        };
        let lines = wrap_styled(&theme.green("hello world"), 6);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "\x1b[38;5;34mhello\x1b[0m");
        assert_eq!(lines[1], "\x1b[38;5;34mworld\x1b[0m");
    }

    #[test]
    fn compact_table_wraps_to_available_width() {
        let info = sample_info();
        for width in [24, 18] {
            let output = render(&info, None, Layout::Compact, false, Some(width));
            assert!(output.lines().all(|line| line.chars().count() <= width));
            assert!(output.contains("User/Host"));
            assert!(output.contains("CPU"));
            assert!(output.contains("Disk"));
            assert!(output.contains("C:"));
            assert!(output.contains("🌡"));

            let output = render(&info, None, Layout::Compact, true, Some(width));
            assert!(output.lines().all(|line| visible_ansi_width(line) <= width));
        }
    }

    #[test]
    #[test]
    fn wsl1_warning_appears_right_of_first_disk() {
        let mut info = sample_info();
        if let Some(wsl) = info.wsl.as_mut() {
            wsl.generation = 1;
        }
        let output = render(&info, None, Layout::NoLogo, false, None);
        let first_disk = output
            .lines()
            .find(|line| line.contains("/  [Distro]"))
            .expect("first disk line");
        assert!(first_disk.contains("⚠ WSL1"));

        let compact = render(&info, None, Layout::Compact, false, Some(80));
        let compact_disk = compact
            .lines()
            .find(|line| line.contains("/  [Distro]"))
            .expect("compact first disk");
        assert!(compact_disk.contains("⚠ WSL1"));
    }

    #[test]
    fn layout_choice_picks_widest_fitting_mode() {
        let info = sample_info();
        let logo = crate::logos::fallback();
        let width_of =
            |layout: Layout| output_width(&render(&info, Some(logo), layout, false, None));
        let normal = width_of(Layout::Normal);
        let small = width_of(Layout::Small);
        let no_logo = width_of(Layout::NoLogo);

        assert_eq!(
            choose_layout(&info, Some(logo), false, normal),
            Layout::Normal
        );
        if small < normal {
            assert_eq!(
                choose_layout(&info, Some(logo), false, small),
                Layout::Small
            );
        }
        if small > no_logo {
            assert_eq!(
                choose_layout(&info, Some(logo), false, no_logo),
                Layout::NoLogo
            );
            assert_eq!(
                choose_layout(&info, Some(logo), false, no_logo - 1),
                Layout::Compact
            );
        }
        assert_eq!(choose_layout(&info, Some(logo), false, 10), Layout::Compact);
    }
}
