# manzfetch

Herramienta de información del sistema, desarrollada en Rust, al estilo de `neofetch`, `screenfetch` o `fastfetch`. Muestra los datos del equipo, hardware y versiones de software y soporta información de WSL. Sin dependencias externas.

```text
manzfetch 0.1.0 - manz.dev

╭─ System ────────────────────────────────────────────────────────────────────────╮
│ └─ User/Host  manz@DESKTOP-XXXX                                                 │
│ └─ Uptime     4 mins                                                            │
│ └─ Load 5m    ▌░░░░░░░░░░░░░░░░░     3%                                         │
╰─────────────────────────────────────────────────────────────────────────────────╯
╭─ OS ────────────────────────────────────────────────────────────────────────────╮
│ └─ Host       Windows 10 (10.0.19045.6466) · x86_64                             │
│ └─ WSL        3.0.5.0 (WSLg 1.0.79)                                             │
│ └─ Distro     Debian GNU/Linux 13 (trixie)                                      │
│ └─ Shell      fish 4.0.2                                                        │
│ └─ Kernel     6.18.58.1-microsoft-standard-WSL2                                 │
╰─────────────────────────────────────────────────────────────────────────────────╯
╭─ Resources ─────────────────────────────────────────────────────────────────────╮
│ CPU           AMD Ryzen 7 5800X 8-Core Processor (8 cores / 16 threads)         │
│ RAM           ███████▉░░░░░░░░░░   43.9%  28.12 GiB / 64.00 GiB  [A · High-end] │
│ GPU           NVIDIA GeForce RTX 5060 Ti                                        │
│ └─ Driver     621.14 (CUDA 13.5)                                                │
│ └─ VRAM       █████████████▉░░░░   77.0%  12.27 GiB / 15.93 GiB  [C · Medium]   │
╰─────────────────────────────────────────────────────────────────────────────────╯
╭─ Disks ─────────────────────────────────────────────────────────────────────────╮
│ └─ Distro [Virtual]  ███████░  983.24 GiB   92%                                 │
│    C:  ███████░  930.90 GiB   99% │ D:  █████░░░    1.82 TiB   57%              │
│    E:  ███████░    4.55 TiB   89%                                               │
╰─────────────────────────────────────────────────────────────────────────────────╯
```

### Cálculo del Tier

La `RAM` y la `VRAM` (GPU) tienen su propio tier:

| Nivel | Letra | Color | GPU / VRAM | RAM |
| --- | --- | --- | --- | --- |
| Very limited | F | Rojo | Integrada, desconocida o VRAM < 2 GiB | < 4 GB |
| Limited | E | Naranja | VRAM de 2 GiB a < 7.5 GiB (tarjetas de 2–6 GB nominales) | 4 GB a < 8 GB |
| Basic | D | Amarillo | VRAM de 7.5 GiB a < 15 GiB (tarjetas de 8–12 GB nominales) | 8 GB a < 16 GB |
| Medium | C | Amarillo-verde | VRAM de 15 GiB a < 18 GiB (tarjetas de 16 GB nominales) | 16 GB a < 32 GB |
| Advanced | B | Verde | VRAM de 18 GiB a < 30 GiB (tarjetas de 20/24 GB) | — |
| High-end | A | Cian | VRAM de 30 GiB a 66 GiB (tarjetas de 32/48/64 GB) | 32 GB a 64 GB nominales (≤ 72 GB) |
| Top | S | Magenta | VRAM > 66 GiB (tarjetas de más de 64 GB) | Más de 64 GB nominales (> 72 GB) |

- Si hay varias GPU se usa la mejor.
- En WSL, la parte roja del fondo del medidor de `RAM` representa la RAM del anfitrión fuera de la asignación de la VM de WSL (no utilizable desde WSL).
- Temperaturas: la GPU se muestra siempre si hay dato. Las temperaturas de CPU y discos solo se consultan con `--temperature` (en WSL vía PowerShell: LibreHardwareMonitor HTTP/WMI, OpenHardwareMonitor, ACPI y `Get-StorageReliabilityCounter`).

## Plataformas soportadas

- **Windows (WSL)**
- **Linux**
- **macOS**

Los datos que no se puedan obtener se muestran como `Unknown` sin abortar la ejecución.

## Uso

Requiere Rust estable (probado en Rust 1.100.1).

```sh
sudo apt install curl build-essential -y
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo --version
```

Una vez instalado Rust. Puedes instalarlo directamente con:

```sh
cargo install --git https://github.com/manzdev/manzfetch
manzfetch --version
```

O clonar el código fuente por esta vía:

```sh
git clone https://github.com/manzdev/manzfetch
cd manzfetch
cargo build --release
cargo install --path .
```

## Uso

```sh
manzfetch
manzfetch --small
manzfetch --no-logo
manzfetch --compact
manzfetch --temperature
```

## Créditos

Los logos ASCII están adaptados de [neofetch](https://github.com/dylanaraps/neofetch) (MIT, Dylan Araps) y [fastfetch](https://github.com/fastfetch-cli/fastfetch) (MIT).

## Licencia

MIT. Véase `LICENSE`.
