# BAWEGA

A terminal GPU monitor and OverdriveN tuner for AMD Radeon Vega 64/56 cards on Windows, written in Rust.

It talks directly to AMD's Adrenalin driver (`atiadlxx.dll`) so you can monitor temps, power, clocks, and fan curves in real time, tweak P-states and limits, or apply saved profiles from the command line without opening Adrenalin or OverdriveNTool.

You can also use this tool in conjunction with windows Task Scheduler to create a task that will auto apply a profile at windows startup (or however you want to do that) since the tool has a CLI.

## Disclaimer
> Use at your own risk. 

> The creator of this program is not responsible for any possible damage that may result when using this software. 

> Overclocking and Undervolting should only be done by people who understand what they are doing and the risks involved.

## Features

- Live terminal UI (`ratatui`) with load, VRAM, and power/thermal graphs
- Vertical bar meters for Edge, Hotspot, HBM2, VRM Core, VRM Mem, VR SOC, and Power
- 2D live fan map showing your 5-point fan curve alongside current temp and fan speed
- Edit GPU P0–P7 clocks/voltages, Memory P-states, Memory Timing Level, Power Target, Max Temp, Fan Curve (P0–P4), Zero RPM, Acoustic Limit, Target Temp, and Min Fan
- Readback verification after applying changes to confirm the driver actually accepted them
- JSON profile management (`profiles.json` stored next to `bawega.exe`) with live diff highlighting in the TUI dropdown
- Scriptable CLI flags to apply/verify profiles or read single sensor values in scripts

## Supported GPUs

- **Full support:** Radeon RX Vega 64 (reference, LC, AIBs), RX Vega 56 (including Vega 64 VBIOS flashes), Vega Frontier Edition
- **Partial support:** Other OverdriveN (`OD v7`) cards like Polaris (RX 400/500) and R9 Fury/290/390, depending on what sensors/tables the VBIOS exposes
- **Not supported:** Radeon VII, RX 5000/6000/7000 (these use Overdrive8), and integrated Ryzen Vega APUs

Requires Windows with AMD Adrenalin drivers installed (uses the system `atiadlxx.dll`).

## Building

You need Rust and the Visual Studio C++ Build Tools (for the Windows MSVC linker):

```powershell
git clone <your-repo-url>
cd bawega
cargo build --release