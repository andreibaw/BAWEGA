use crate::adl::AdlSession;
use crate::models::{GpuDevice, GpuSnapshot};
use crate::profiles::{store_path, verify_applied, ProfileStore};
use serde::Serialize;
use std::time::Duration;

#[derive(Clone, Debug)]
enum QueryField {
    Json,
    GpuCount,
    GpuName,
    ActiveProfile,
    CoreTemp,
    HotspotTemp,
    HbmTemp,
    VrmCoreTemp,
    VrmMemTemp,
    VrSocTemp,
    CoreClock,
    MemClock,
    GpuLoad,
    CorePState,
    MemPState,
    Vddc,
    MemVolt,
    PcieLanes,
    PcieMaxLanes,
    PcieSpeed,
    Power,
    ChipPower,
    VramUsed,
    VramTotal,
    VramPct,
    FanRpm,
    FanPct,
    Throttled,
    PowerTarget,
    MaxTemp,
    TimingLevel,
    ZeroRpm,
    AcousticLimit,
    TargetTemp,
    MinFan,
    GpuPStates,
    GpuPStateOne(usize),
    MemPStates,
    MemPStateOne(usize),
    FanCurve,
    FanCurveOne(usize),
}

enum CliAction {
    RunTui,
    Help,
    List,
    Apply(String, usize),
    Verify(String, usize),
    Reset(usize),
    Queries(Vec<QueryField>, usize),
}

#[derive(Serialize)]
struct JsonOutput<'a> {
    gpu: &'a GpuDevice,
    active_profile: Option<String>,
    snapshot: &'a GpuSnapshot,
}

pub fn try_run() -> Option<i32> {
    match parse_cli() {
        Ok(CliAction::RunTui) => None,
        Ok(action) => Some(run_cli(action)),
        Err(e) => {
            eprintln!("Error: {}\nRun with --help for usage.", e);
            Some(1)
        }
    }
}

fn parse_cli() -> Result<CliAction, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return Ok(CliAction::RunTui);
    }

    let mut gpu_idx = 0usize;
    let mut apply_name: Option<String> = None;
    let mut verify_name: Option<String> = None;
    let mut list_only = false;
    let mut reset_only = false;
    let mut queries = Vec::new();

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" | "/?" => return Ok(CliAction::Help),
            "-l" | "--list" => list_only = true,
            "--reset" => reset_only = true,
            "-g" | "--gpu" => {
                i += 1;
                let val = args.get(i).ok_or("Missing GPU index after --gpu")?;
                gpu_idx = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid GPU index '{}'", val))?;
            }
            "-p" | "--profile" | "--apply" => {
                i += 1;
                let name = args.get(i).ok_or("Missing profile name after --profile")?;
                apply_name = Some(name.clone());
            }
            "--verify" => {
                i += 1;
                let name = args.get(i).ok_or("Missing profile name after --verify")?;
                verify_name = Some(name.clone());
            }
            "--json" => queries.push(QueryField::Json),
            "--gpucount" => queries.push(QueryField::GpuCount),
            "--gpuname" => queries.push(QueryField::GpuName),
            "--activeprofile" => queries.push(QueryField::ActiveProfile),
            "--coretemp" | "--edgetemp" => queries.push(QueryField::CoreTemp),
            "--hotspottemp" | "--junctiontemp" => queries.push(QueryField::HotspotTemp),
            "--hbmtemp" | "--memtemp" => queries.push(QueryField::HbmTemp),
            "--vrmcoretemp" => queries.push(QueryField::VrmCoreTemp),
            "--vrmmemtemp" => queries.push(QueryField::VrmMemTemp),
            "--vrsoctemp" => queries.push(QueryField::VrSocTemp),
            "--coreclock" => queries.push(QueryField::CoreClock),
            "--memclock" => queries.push(QueryField::MemClock),
            "--gpuload" | "--load" => queries.push(QueryField::GpuLoad),
            "--corepstate" => queries.push(QueryField::CorePState),
            "--mempstate" => queries.push(QueryField::MemPState),
            "--vddc" | "--corevolt" => queries.push(QueryField::Vddc),
            "--memvolt" => queries.push(QueryField::MemVolt),
            "--pcielanes" => queries.push(QueryField::PcieLanes),
            "--pciemaxlanes" => queries.push(QueryField::PcieMaxLanes),
            "--pciespeed" => queries.push(QueryField::PcieSpeed),
            "--power" => queries.push(QueryField::Power),
            "--chippower" => queries.push(QueryField::ChipPower),
            "--vramused" => queries.push(QueryField::VramUsed),
            "--vramtotal" => queries.push(QueryField::VramTotal),
            "--vrampct" => queries.push(QueryField::VramPct),
            "--fanrpm" => queries.push(QueryField::FanRpm),
            "--fanpct" => queries.push(QueryField::FanPct),
            "--throttled" => queries.push(QueryField::Throttled),
            "--powertarget" => queries.push(QueryField::PowerTarget),
            "--maxtemp" => queries.push(QueryField::MaxTemp),
            "--timinglevel" => queries.push(QueryField::TimingLevel),
            "--zerorpm" => queries.push(QueryField::ZeroRpm),
            "--acousticlimit" => queries.push(QueryField::AcousticLimit),
            "--targettemp" => queries.push(QueryField::TargetTemp),
            "--minfan" => queries.push(QueryField::MinFan),
            "--gpupstates" => queries.push(QueryField::GpuPStates),
            "--gpupstate" => {
                i += 1;
                let lvl = args
                    .get(i)
                    .ok_or("Missing level (0-7) after --gpupstate")?
                    .parse::<usize>()
                    .map_err(|_| "Invalid P-state index after --gpupstate")?;
                queries.push(QueryField::GpuPStateOne(lvl));
            }
            "--mempstates" => queries.push(QueryField::MemPStates),
            "--mempstatecfg" => {
                i += 1;
                let lvl = args
                    .get(i)
                    .ok_or("Missing level (0-3) after --mempstatecfg")?
                    .parse::<usize>()
                    .map_err(|_| "Invalid memory P-state index after --mempstatecfg")?;
                queries.push(QueryField::MemPStateOne(lvl));
            }
            "--fancurve" => queries.push(QueryField::FanCurve),
            "--fancurvept" => {
                i += 1;
                let lvl = args
                    .get(i)
                    .ok_or("Missing point (0-4) after --fancurvept")?
                    .parse::<usize>()
                    .map_err(|_| "Invalid fan curve point after --fancurvept")?;
                queries.push(QueryField::FanCurveOne(lvl));
            }
            other if !other.starts_with('-') && apply_name.is_none() => {
                apply_name = Some(other.to_string());
            }
            other => return Err(format!("Unknown argument: {}", other)),
        }
        i += 1;
    }

    if list_only {
        return Ok(CliAction::List);
    }
    if reset_only {
        return Ok(CliAction::Reset(gpu_idx));
    }
    if let Some(name) = verify_name {
        return Ok(CliAction::Verify(name, gpu_idx));
    }
    if let Some(name) = apply_name {
        return Ok(CliAction::Apply(name, gpu_idx));
    }
    if !queries.is_empty() {
        return Ok(CliAction::Queries(queries, gpu_idx));
    }
    Ok(CliAction::RunTui)
}

fn run_cli(action: CliAction) -> i32 {
    match action {
        CliAction::RunTui => unreachable!(),
        CliAction::Help => {
            print_help();
            0
        }
        CliAction::List => match ProfileStore::load() {
            Ok(store) => {
                println!("Profile file: {}", store_path().display());
                if store.profiles.is_empty() {
                    println!("(no saved profiles)");
                } else {
                    for p in &store.profiles {
                        println!("  - {}", p.name);
                    }
                }
                0
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                1
            }
        },
        CliAction::Apply(name, gpu_idx) => apply_and_verify(&name, gpu_idx),
        CliAction::Verify(name, gpu_idx) => verify_only(&name, gpu_idx),
        CliAction::Reset(gpu_idx) => {
            let Ok((session, gpu)) = open_gpu(gpu_idx) else {
                return 1;
            };
            match session.reset_defaults(&gpu) {
                Ok(msg) => {
                    println!("[OK] {}", msg);
                    0
                }
                Err(e) => {
                    eprintln!("[ERROR] {}", e);
                    1
                }
            }
        }
        CliAction::Queries(fields, gpu_idx) => run_queries(&fields, gpu_idx),
    }
}

fn open_gpu(gpu_idx: usize) -> Result<(AdlSession, GpuDevice), ()> {
    let session = match AdlSession::new() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: {}", e);
            return Err(());
        }
    };
    let Some(gpu) = session.gpus.get(gpu_idx).cloned() else {
        eprintln!(
            "Error: GPU index {} not found ({} GPU(s) detected).",
            gpu_idx,
            session.gpus.len()
        );
        return Err(());
    };
    Ok((session, gpu))
}

fn apply_and_verify(name: &str, gpu_idx: usize) -> i32 {
    let store = match ProfileStore::load() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: {}", e);
            return 1;
        }
    };
    let Some(prof) = store.find(name) else {
        eprintln!(
            "Error: Profile '{}' not found in {}.",
            name,
            store_path().display()
        );
        return 1;
    };
    let Ok((session, gpu)) = open_gpu(gpu_idx) else {
        return 1;
    };

    if let Err(e) = session.apply_profile(&gpu, &prof.settings) {
        eprintln!("[ERROR] Apply failed for '{}': {}", prof.name, e);
        return 1;
    }

    std::thread::sleep(Duration::from_millis(80));
    let actual = session.poll(&gpu).profile;
    let mismatches = verify_applied(&prof.settings, &actual);

    if mismatches.is_empty() {
        println!(
            "[OK] Applied & verified '{}' on GPU {} ({}):",
            prof.name, gpu_idx, gpu.name
        );
        println!("  GPU P-States:  {} level(s) matched", prof.settings.gpu_pstates.len());
        let mem_ctrl = prof
            .settings
            .mem_pstates
            .iter()
            .filter(|p| p.controllable)
            .count();
        println!("  Mem P-States:  {} controllable level(s) matched", mem_ctrl);
        if let Some(tl) = prof.settings.timing_level {
            println!("  Timing Level:  {} matched", tl);
        }
        if let Some(pt) = prof.settings.power_target_pct {
            println!("  Power Target:  {:+}% matched", pt);
        }
        if let Some(mt) = prof.settings.max_operating_temp {
            println!("  Max Temp:      {} C matched", mt);
        }
        if !prof.settings.fan_curve.is_empty() {
            println!(
                "  Fan Curve:     {} point(s) matched",
                prof.settings.fan_curve.len()
            );
        }
        if let Some(z) = prof.settings.zero_rpm {
            println!("  Zero RPM:      {} matched", if z { "ON" } else { "OFF" });
        }
        if let Some(ac) = prof.settings.acoustic_limit_mhz {
            println!("  Acoustic Lim:  {} MHz matched", ac);
        }
        0
    } else {
        eprintln!(
            "[ERROR] Profile '{}' was sent, but {} value(s) did NOT match driver readback:",
            prof.name,
            mismatches.len()
        );
        for m in &mismatches {
            eprintln!("  - {}", m);
        }
        1
    }
}

fn verify_only(name: &str, gpu_idx: usize) -> i32 {
    let store = match ProfileStore::load() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: {}", e);
            return 1;
        }
    };
    let Some(prof) = store.find(name) else {
        eprintln!("Error: Profile '{}' not found.", name);
        return 1;
    };
    let Ok((session, gpu)) = open_gpu(gpu_idx) else {
        return 1;
    };
    let actual = session.poll(&gpu).profile;
    let mismatches = verify_applied(&prof.settings, &actual);

    if mismatches.is_empty() {
        println!(
            "[OK] GPU {} ({}) currently matches profile '{}'.",
            gpu_idx, gpu.name, prof.name
        );
        0
    } else {
        println!(
            "[MISMATCH] GPU {} ({}) differs from '{}' ({} difference(s)):",
            gpu_idx,
            gpu.name,
            prof.name,
            mismatches.len()
        );
        for m in mismatches {
            println!("  - {}", m);
        }
        1
    }
}

fn run_queries(fields: &[QueryField], gpu_idx: usize) -> i32 {
    let Ok((session, gpu)) = open_gpu(gpu_idx) else {
        return 1;
    };
    let snap = session.poll(&gpu);
    let mut exit_code = 0;

    for field in fields {
        match field {
            QueryField::Json => {
                let active_profile = ProfileStore::load().ok().and_then(|st| {
                    st.profiles
                        .into_iter()
                        .find(|p| verify_applied(&p.settings, &snap.profile).is_empty())
                        .map(|p| p.name)
                });
                let out = JsonOutput {
                    gpu: &gpu,
                    active_profile,
                    snapshot: &snap,
                };
                match serde_json::to_string_pretty(&out) {
                    Ok(j) => println!("{}", j),
                    Err(e) => {
                        eprintln!("JSON error: {}", e);
                        return 1;
                    }
                }
            }
            QueryField::GpuCount => println!("{}", session.gpus.len()),
            QueryField::GpuName => println!("{}", gpu.name),
            QueryField::ActiveProfile => {
                let name = ProfileStore::load()
                    .ok()
                    .and_then(|st| {
                        st.profiles
                            .into_iter()
                            .find(|p| verify_applied(&p.settings, &snap.profile).is_empty())
                            .map(|p| p.name)
                    })
                    .unwrap_or_else(|| "custom".to_string());
                println!("{}", name);
            }
            QueryField::CoreTemp => print_opt_f64(snap.temp_edge_c, 1, &mut exit_code),
            QueryField::HotspotTemp => print_opt_f64(snap.temp_hotspot_c, 1, &mut exit_code),
            QueryField::HbmTemp => print_opt_f64(snap.temp_hbm_c, 1, &mut exit_code),
            QueryField::VrmCoreTemp => print_opt_f64(snap.temp_vrm_core_c, 1, &mut exit_code),
            QueryField::VrmMemTemp => print_opt_f64(snap.temp_vrm_mem_c, 1, &mut exit_code),
            QueryField::VrSocTemp => print_opt_f64(snap.temp_vrsoc_c, 1, &mut exit_code),
            QueryField::CoreClock => println!("{:.0}", snap.core_clock_mhz),
            QueryField::MemClock => println!("{:.0}", snap.mem_clock_mhz),
            QueryField::GpuLoad => println!("{}", snap.gpu_load_pct),
            QueryField::CorePState => println!("{}", snap.active_core_pstate),
            QueryField::MemPState => println!("{}", snap.active_mem_pstate),
            QueryField::Vddc => println!("{}", snap.vddc_mv),
            QueryField::MemVolt => print_opt_i32(snap.mem_mv, &mut exit_code),
            QueryField::PcieLanes => println!("{}", snap.pcie_lanes),
            QueryField::PcieMaxLanes => println!("{}", snap.pcie_max_lanes),
            QueryField::PcieSpeed => println!("{}", snap.pcie_speed_mts),
            QueryField::Power => {
                print_opt_f64(snap.power_total_w.or(snap.power_chip_w), 1, &mut exit_code)
            }
            QueryField::ChipPower => print_opt_f64(snap.power_chip_w, 1, &mut exit_code),
            QueryField::VramUsed => print_opt_i64(snap.vram_used_mb, &mut exit_code),
            QueryField::VramTotal => println!("{}", gpu.vram_total_mb),
            QueryField::VramPct => {
                let pct = match (snap.vram_used_mb, gpu.vram_total_mb) {
                    (Some(u), t) if t > 0 => Some((u * 100) / t),
                    _ => None,
                };
                print_opt_i64(pct, &mut exit_code);
            }
            QueryField::FanRpm => print_opt_i32(snap.fan_rpm, &mut exit_code),
            QueryField::FanPct => print_opt_i32(snap.fan_pct, &mut exit_code),
            QueryField::Throttled => match snap.throttled {
                Some(b) => println!("{}", b),
                None => {
                    println!("N/A");
                    exit_code = 1;
                }
            },
            QueryField::PowerTarget => {
                print_opt_i32(snap.profile.power_target_pct, &mut exit_code)
            }
            QueryField::MaxTemp => {
                print_opt_i32(snap.profile.max_operating_temp, &mut exit_code)
            }
            QueryField::TimingLevel => print_opt_i32(snap.profile.timing_level, &mut exit_code),
            QueryField::ZeroRpm => match snap.profile.zero_rpm {
                Some(b) => println!("{}", b),
                None => {
                    println!("N/A");
                    exit_code = 1;
                }
            },
            QueryField::AcousticLimit => {
                print_opt_i32(snap.profile.acoustic_limit_mhz, &mut exit_code)
            }
            QueryField::TargetTemp => print_opt_i32(snap.profile.fan_target_temp, &mut exit_code),
            QueryField::MinFan => print_opt_i32(snap.profile.fan_min_limit, &mut exit_code),
            QueryField::GpuPStates => {
                for p in &snap.profile.gpu_pstates {
                    println!(
                        "P{} {} {} {}",
                        p.level,
                        p.clock_mhz,
                        p.mv,
                        if p.enabled { 1 } else { 0 }
                    );
                }
            }
            QueryField::GpuPStateOne(lvl) => {
                if let Some(p) = snap.profile.gpu_pstates.iter().find(|p| p.level == *lvl) {
                    println!(
                        "{} {} {}",
                        p.clock_mhz,
                        p.mv,
                        if p.enabled { 1 } else { 0 }
                    );
                } else {
                    println!("N/A");
                    exit_code = 1;
                }
            }
            QueryField::MemPStates => {
                for p in &snap.profile.mem_pstates {
                    println!(
                        "P{} {} {} {}",
                        p.level,
                        p.clock_mhz,
                        p.mv,
                        if p.enabled { 1 } else { 0 }
                    );
                }
            }
            QueryField::MemPStateOne(lvl) => {
                if let Some(p) = snap.profile.mem_pstates.iter().find(|p| p.level == *lvl) {
                    println!(
                        "{} {} {}",
                        p.clock_mhz,
                        p.mv,
                        if p.enabled { 1 } else { 0 }
                    );
                } else {
                    println!("N/A");
                    exit_code = 1;
                }
            }
            QueryField::FanCurve => {
                for f in &snap.profile.fan_curve {
                    println!("P{} {} {}", f.level, f.temp_c, f.speed_pct);
                }
            }
            QueryField::FanCurveOne(lvl) => {
                if let Some(f) = snap.profile.fan_curve.iter().find(|f| f.level == *lvl) {
                    println!("{} {}", f.temp_c, f.speed_pct);
                } else {
                    println!("N/A");
                    exit_code = 1;
                }
            }
        }
    }

    exit_code
}

fn print_opt_f64(opt: Option<f64>, decimals: usize, exit_code: &mut i32) {
    match opt {
        Some(v) => println!("{:.1$}", v, decimals),
        None => {
            println!("N/A");
            *exit_code = 1;
        }
    }
}

fn print_opt_i32(opt: Option<i32>, exit_code: &mut i32) {
    match opt {
        Some(v) => println!("{}", v),
        None => {
            println!("N/A");
            *exit_code = 1;
        }
    }
}

fn print_opt_i64(opt: Option<i64>, exit_code: &mut i32) {
    match opt {
        Some(v) => println!("{}", v),
        None => {
            println!("N/A");
            *exit_code = 1;
        }
    }
}

fn print_help() {
    println!("BAWEGA - Tuner and Monitor software for Vega 64/56 GPUs");
    println!("Created by AndreiBaw");
    println!();
    println!();
    println!("Usage:");
    println!("  bawega.exe                         Launch interactive TUI");
    println!("  bawega.exe --profile <name>        Apply profile and verify every value readback");
    println!("  bawega.exe --verify <name>         Check if live GPU matches saved profile");
    println!("  bawega.exe --reset                 Reset GPU to driver defaults");
    println!("  bawega.exe --list                  List profiles in profiles.json");
    println!("  bawega.exe --gpu <index> ...       Target specific AMD GPU (default 0)");
    println!();
    println!("Scriptable Telemetry Queries (prints raw value; multiple flags allowed):");
    println!("  --json                             Dump full live snapshot & profile as JSON");
    println!("  --gpucount | --gpuname | --activeprofile");
    println!("  --coretemp | --hotspottemp | --hbmtemp | --vrmcoretemp | --vrmmemtemp | --vrsoctemp");
    println!("  --coreclock | --memclock | --gpuload | --corepstate | --mempstate");
    println!("  --vddc | --memvolt | --pcielanes | --pciemaxlanes | --pciespeed");
    println!("  --power | --chippower | --vramused | --vramtotal | --vrampct");
    println!("  --fanrpm | --fanpct | --throttled");
    println!("  --powertarget | --maxtemp | --timinglevel | --zerorpm");
    println!("  --acousticlimit | --targettemp | --minfan");
    println!("  --gpupstates | --gpupstate <0-7>   --mempstates | --mempstatecfg <0-3>");
    println!("  --fancurve | --fancurvept <0-4>");
}