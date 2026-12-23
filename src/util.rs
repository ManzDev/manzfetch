//! Small helpers for reading files, running commands and formatting values.

use std::fs;
use std::process::Command;

/// Read a file as UTF-8. Returns `None` when the file cannot be read.
pub fn read_file(path: &str) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// Read a file, trim surrounding whitespace and return `None` when empty.
pub fn read_trim(path: &str) -> Option<String> {
    read_file(path)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Run a command and return its trimmed stdout.
///
/// Returns `None` on spawn failure, a non-zero exit status or empty output.
pub fn cmd_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = decode_output(&output.stdout);
    let trimmed = text.trim().trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Decode command output as UTF-8, falling back to UTF-16 when needed.
///
/// Windows console tools invoked from WSL (such as `wsl.exe`) write UTF-16LE
/// without a BOM, so plain UTF-8 decoding would interleave NUL bytes.
fn decode_output(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        return decode_utf16le(&bytes[2..]);
    }
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    let sample = &bytes[..bytes.len().min(256)];
    let pairs = sample.len() / 2;
    let nul_odd = sample
        .iter()
        .skip(1)
        .step_by(2)
        .filter(|&&b| b == 0)
        .count();
    if pairs > 0 && nul_odd * 3 >= pairs * 2 {
        return decode_utf16le(bytes);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

fn decode_utf16le(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

/// Format a byte count using binary units.
pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const GIB: f64 = KIB * KIB * KIB;
    let value = bytes as f64;
    if value >= GIB * KIB {
        format!("{:.2} TiB", value / (GIB * KIB))
    } else if value >= GIB {
        format!("{:.2} GiB", value / GIB)
    } else if value >= KIB * KIB {
        format!("{:.0} MiB", value / (KIB * KIB))
    } else if value >= KIB {
        format!("{:.0} KiB", value / KIB)
    } else {
        format!("{bytes} B")
    }
}

/// Format a duration in seconds as a human-readable uptime string.
pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days} {}", if days == 1 { "day" } else { "days" }));
    }
    if hours > 0 {
        parts.push(format!(
            "{hours} {}",
            if hours == 1 { "hour" } else { "hours" }
        ));
    }
    if minutes > 0 {
        parts.push(format!(
            "{minutes} {}",
            if minutes == 1 { "min" } else { "mins" }
        ));
    }
    if parts.is_empty() {
        parts.push(format!(
            "{seconds} {}",
            if seconds == 1 { "sec" } else { "secs" }
        ));
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1 KiB");
        assert_eq!(format_bytes(1024 * 1024), "1 MiB");
        assert_eq!(format_bytes(3u64 * 1024 * 1024 * 1024), "3.00 GiB");
        assert_eq!(format_bytes(2u64 * 1024 * 1024 * 1024 * 1024), "2.00 TiB");
    }

    #[test]
    fn formats_uptime() {
        assert_eq!(format_uptime(45), "45 secs");
        assert_eq!(format_uptime(60), "1 min");
        assert_eq!(format_uptime(3_600), "1 hour");
        assert_eq!(format_uptime(90_061), "1 day, 1 hour, 1 min");
    }

    #[test]
    fn decodes_utf16_without_bom() {
        let bytes: Vec<u8> = "WSL version: 3.0.5.0\r\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode_output(&bytes), "WSL version: 3.0.5.0\r\n");
    }

    #[test]
    fn keeps_plain_utf8() {
        assert_eq!(decode_output("hola ñ".as_bytes()), "hola ñ");
    }
}
