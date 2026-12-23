//! manzfetch: a small, dependency-free system information fetch tool.

mod info;
mod logos;
mod render;
mod util;

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy)]
enum ColorChoice {
    Auto,
    Always,
    Never,
}

struct Options {
    logo: Option<String>,
    no_logo: bool,
    small: bool,
    color: ColorChoice,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("manzfetch: {message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let mut options = Options {
        logo: None,
        no_logo: false,
        small: false,
        color: ColorChoice::Auto,
    };

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "-V" | "--version" => {
                println!("manzfetch {VERSION}");
                return Ok(());
            }
            "--small" => options.small = true,
            "--no-logo" => options.no_logo = true,
            "--no-color" => options.color = ColorChoice::Never,
            "--color" => options.color = ColorChoice::Always,
            "--list-logos" => {
                print_logos();
                return Ok(());
            }
            "--logo" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--logo requiere un valor (prueba --list-logos)".to_string())?;
                options.logo = Some(value);
            }
            other if other.starts_with("--logo=") => {
                options.logo = Some(other["--logo=".len()..].to_string());
            }
            other => {
                return Err(format!("opción desconocida '{other}' (prueba --help)"));
            }
        }
    }

    let info = info::collect();

    let logo = if options.no_logo {
        None
    } else {
        Some(match options.logo.as_deref() {
            Some(name) if !name.eq_ignore_ascii_case("auto") => logos::find(name)
                .ok_or_else(|| format!("logo desconocido '{name}' (prueba --list-logos)"))?,
            _ => logos::for_distro(&info.os_id, &info.os_like).unwrap_or_else(logos::fallback),
        })
    };

    let color = colors_enabled(options.color);
    let output = render::render(&info, logo, options.small, color);

    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(output.as_bytes())
        .map_err(|err| format!("no se pudo escribir la salida: {err}"))?;
    Ok(())
}

fn colors_enabled(choice: ColorChoice) -> bool {
    match choice {
        ColorChoice::Always => true,
        ColorChoice::Never => false,
        ColorChoice::Auto => {
            if std::env::var("NO_COLOR")
                .map(|value| !value.is_empty())
                .unwrap_or(false)
            {
                return false;
            }
            if std::env::var("TERM")
                .map(|term| term == "dumb")
                .unwrap_or(false)
            {
                return false;
            }
            std::io::stdout().is_terminal()
        }
    }
}

fn print_help() {
    println!(
        "\
manzfetch {VERSION}
Muestra información del sistema junto a un logo ASCII.

USO:
    manzfetch [OPCIONES]

OPCIONES:
    --logo <nombre>    Usa un logo concreto (ver --list-logos)
    --no-logo          Oculta el logo y muestra solo la información
    --small            Usa el logo compacto si está disponible
    --no-color         Desactiva los colores ANSI
    --color            Fuerza colores ANSI aunque la salida no sea una terminal
    --list-logos       Lista los logos disponibles
    -h, --help         Muestra esta ayuda
    -V, --version      Muestra la versión

Información mostrada: SO anfitrión, WSL (si aplica), CPU, RAM, GPU, VRAM,
batería, discos, kernel, uptime con carga media y shell. Compatible con
Linux, WSL y macOS. Respeta la variable de entorno NO_COLOR."
    );
}

fn print_logos() {
    println!("Logos disponibles (úsalos con --logo <nombre>):\n");
    for chunk in logos::LOGOS.chunks(4) {
        let row: String = chunk
            .iter()
            .map(|logo| format!("{:<16}", logo.name))
            .collect();
        println!("  {}", row.trim_end());
    }
}
