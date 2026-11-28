use serde::{Deserialize, Serialize};
use std::ffi::c_int;

#[derive(Clone, Debug, Serialize)]
pub struct GpuDevice {
    pub adapter_index: c_int,
    pub name: String,
    pub bdf: (c_int, c_int, c_int),
    pub od_version: c_int,
    pub memory_type: String,
    pub vram_total_mb: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PState {
    pub level: usize,
    pub clock_mhz: i32,
    pub mv: i32,
    pub enabled: bool,
    pub controllable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FanPoint {
    pub level: usize,
    pub temp_c: i32,
    pub speed_pct: i32,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ParamBounds {
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub default: i32,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct OdnRanges {
    pub gpu_clock_mhz: ParamBounds,
    pub mem_clock_mhz: ParamBounds,
    pub vddc_mv: ParamBounds,
    pub power_pct: ParamBounds,
    pub max_temp_c: ParamBounds,
    pub fan_temp_c: ParamBounds,
    pub fan_speed_pct: ParamBounds,
    pub acoustic_mhz: ParamBounds,
    pub timing_levels: Vec<i32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditableProfile {
    pub gpu_pstates: Vec<PState>,
    pub mem_pstates: Vec<PState>,
    pub timing_level: Option<i32>,
    pub fan_curve: Vec<FanPoint>,
    pub zero_rpm: Option<bool>,
    pub acoustic_limit_mhz: Option<i32>,
    pub fan_target_temp: Option<i32>,
    pub fan_min_limit: Option<i32>,
    pub power_target_pct: Option<i32>,
    pub max_operating_temp: Option<i32>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct GpuSnapshot {
    pub profile: EditableProfile,
    pub ranges: OdnRanges,
    pub timing_default: Option<i32>,
    pub fan_rpm: Option<i32>,
    pub fan_pct: Option<i32>,
    pub core_clock_mhz: f64,
    pub mem_clock_mhz: f64,
    pub gpu_load_pct: i32,
    pub active_core_pstate: i32,
    pub active_mem_pstate: i32,
    pub vddc_mv: i32,
    pub mem_mv: Option<i32>,
    pub pcie_lanes: i32,
    pub pcie_max_lanes: i32,
    pub pcie_speed_mts: i32,
    pub temp_edge_c: Option<f64>,
    pub temp_hotspot_c: Option<f64>,
    pub temp_hbm_c: Option<f64>,
    pub temp_vrm_core_c: Option<f64>,
    pub temp_vrm_mem_c: Option<f64>,
    pub temp_vrsoc_c: Option<f64>,
    pub power_total_w: Option<f64>,
    pub power_chip_w: Option<f64>,
    pub vram_used_mb: Option<i64>,
    pub throttled: Option<bool>,
}