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

/// Render the complete fetch output. When `logo` is `None` only the
/// information column is printed.
pub fn render(info: &SystemInfo, logo: Option<&Logo>, small: bool, color: bool) -> String {
    let (theme, art) = match logo {
        Some(logo) => {
            let art = if small {
                logo.small.as_ref().unwrap_or(&logo.full)
            } else {
                &logo.full
            };
            (Theme::new(color, art), Some(art))
        }
        None => (Theme::plain(color), None),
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

    if theme.enabled {
        lines.push(format!(
            "{} {} - {}",
            theme.accent_bold(TITLE),
            theme.gray(VERSION),
            theme.gray(SITE)
        ));
    } else {
        lines.push(format!("{TITLE} {VERSION} - {SITE}"));
    }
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
            rows.push(Row::main("GPU", gpu.name.clone()));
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
    disk_table(&info.disks, theme)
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
        (None, None) => return cpu.model.clone(),
    };
    format!("{} ({details})", cpu.model)
}

fn ram_value(ram: Option<&MemInfo>, theme: &Theme) -> String {
    let Some(ram) = ram else {
        return "Unknown".to_string();
    };
    match ram.available {
        Some(available) => {
            let available = available.min(ram.total);
            let used = ram.total.saturating_sub(available);
            meter_line(used, ram.total, theme)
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
    let used = if total == 0 { 0 } else { used.min(total) };
    let percent = if total == 0 {
        0.0
    } else {
        used as f64 * 100.0 / total as f64
    };
    format!(
        "{}  {}  {} / {}",
        render_meter(used, total, theme),
        theme.bold(&format!("{:>5.1}%", percent)),
        format_bytes(used),
        format_bytes(total)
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
fn disk_table(disks: &[DiskInfo], theme: &Theme) -> Vec<String> {
    struct Entry {
        name_plain: String,
        name_styled: String,
        meter_styled: String,
        total: String,
        pct_styled: String,
    }

    fn make_entry(disk: &DiskInfo, theme: &Theme) -> Entry {
        let percent = if disk.total == 0 {
            0.0
        } else {
            (disk.used.min(disk.total) as f64 / disk.total as f64 * 100.0).clamp(0.0, 100.0)
        };
        let pct_plain = format!("{percent:>3.0}%");
        let (used_part, empty_part) = disk_meter_parts(disk.used, disk.total, DISK_METER_WIDTH);
        let meter_styled = format!("{}{}", theme.green(&used_part), theme.gray(&empty_part));
        let (name_plain, name_styled) = if disk.kind == "Windows" {
            (disk.name.clone(), disk.name.clone())
        } else {
            let tag = format!("[{}]", disk.kind);
            (
                format!("{} {}", disk.name, tag),
                format!("{} {}", disk.name, theme.gray(&tag)),
            )
        };
        Entry {
            name_plain,
            name_styled,
            meter_styled,
            total: format_bytes(disk.total),
            pct_styled: theme.bold(&pct_plain),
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
        .map(|entry| entry.total.chars().count())
        .max()
        .unwrap_or(0);

    // Distro row: same layout as before (its own row with └─).
    let distro_label = format!("{}{}", theme.gray("└─ "), distro.name_styled);
    let distro_pad = " ".repeat(all_name_width.saturating_sub(distro.name_plain.chars().count()));
    let distro_total = format!("{:>width$}", distro.total, width = all_total_width);
    let mut lines = vec![format!(
        "{distro_label}{distro_pad}  {}  {distro_total}  {}",
        distro.meter_styled, distro.pct_styled
    )];

    if rest.is_empty() {
        return lines;
    }

    // Remaining disks in a compact, aligned grid.
    let name_width = rest
        .iter()
        .map(|entry| entry.name_plain.chars().count())
        .max()
        .unwrap_or(0);
    let total_width = rest
        .iter()
        .map(|entry| entry.total.chars().count())
        .max()
        .unwrap_or(0);
    let cell_width = name_width + 2 + DISK_METER_WIDTH + 2 + total_width + 2 + 4;
    let columns = ((DISK_GRID_WIDTH + DISK_GRID_GAP) / (cell_width + DISK_GRID_GAP))
        .max(1)
        .min(rest.len());

    let cells: Vec<String> = rest
        .iter()
        .map(|entry| {
            let name_pad = " ".repeat(name_width.saturating_sub(entry.name_plain.chars().count()));
            let total_cell = format!("{:>width$}", entry.total, width = total_width);
            format!(
                "{}{}  {}  {}  {}",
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
        assert!(line.contains(" / 100 B"));
    }

    #[test]
    fn cpu_includes_cores_and_threads() {
        let cpu = CpuInfo {
            model: "CPU".to_string(),
            cores: Some(8),
            threads: Some(16),
        };
        assert_eq!(cpu_value(&cpu), "CPU (8 cores / 16 threads)");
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
        };
        let disks = vec![
            disk("Distro", "Virtual", 1000, 500),
            disk("C:", "Windows", 2000, 1000),
            disk("D:", "Windows", 500, 250),
            disk("E:", "Windows", 250, 200),
            disk("F:", "Windows", 1000, 100),
        ];
        let lines = disk_table(&disks, &theme);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("└─ Distro [Virtual]  "));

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

        assert_eq!(meter_positions(&lines[0]), vec![21]);
        assert!(lines[0].contains("████░░░░"));
        let separator = lines[1]
            .chars()
            .position(|c| c == '│')
            .expect("column separator");
        // Second cell starts after " │ "; then name (2) + two spaces.
        let expected = vec![7, separator + 2 + 2 + 2];
        for line in &lines[1..] {
            assert!(line.starts_with("   "));
            assert_eq!(meter_positions(line), expected);
            assert!(!line.contains("[Windows]"));
        }
        assert!(lines[1].contains("C:") && lines[1].contains("D:"));
        assert!(lines[2].contains("E:") && lines[2].contains("F:"));
    }
}
