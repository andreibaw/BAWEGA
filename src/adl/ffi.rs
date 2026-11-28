#![allow(dead_code)]

use crate::models::ParamBounds;
use libloading::Library;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::ptr::null_mut;

pub(super) const ADL_OK: c_int = 0;
pub(super) const ADL_MAX_PATH: usize = 256;
pub(super) const AMD_VENDOR_ID_DEC: c_int = 1002;
pub(super) const AMD_VENDOR_ID_HEX: c_int = 0x1002;
pub(super) const MAX_ODN_LEVELS: usize = 16;

pub(super) const ODN_CONTROL_DEFAULT: c_int = 1;
pub(super) const ODN_CONTROL_AUTO: c_int = 2;
pub(super) const ODN_CONTROL_MANUAL: c_int = 3;

pub(super) const ODN_COUNT: c_int = 16;
pub(super) const ODN_EXT_AC_TIMING: usize = 0;
pub(super) const ODN_EXT_FAN_ZERO_RPM: usize = 1;
pub(super) const ODN_EXT_FAN_CURVE_TEMP_1: usize = 5;

pub(super) const PMLOG_TEMP_EDGE: usize = 8;
pub(super) const PMLOG_TEMP_MEM: usize = 9;
pub(super) const PMLOG_TEMP_VRVDDC: usize = 10;
pub(super) const PMLOG_TEMP_VRMVDD: usize = 11;
pub(super) const PMLOG_FAN_RPM: usize = 14;
pub(super) const PMLOG_FAN_PCT: usize = 15;
pub(super) const PMLOG_ACTIVITY_GFX: usize = 19;
pub(super) const PMLOG_GFX_VOLTAGE: usize = 21;
pub(super) const PMLOG_MEM_VOLTAGE: usize = 22;
pub(super) const PMLOG_ASIC_POWER: usize = 23;
pub(super) const PMLOG_TEMP_VRSOC: usize = 24;
pub(super) const PMLOG_TEMP_HOTSPOT: usize = 27;
pub(super) const PMLOG_GFX_POWER: usize = 30;

pub(super) const ADL_FANCTRL_SPEED_TYPE_PERCENT: c_int = 0x0000_0001;
pub(super) const ADL_FANCTRL_SPEED_TYPE_RPM: c_int = 0x0000_0002;

pub(super) type AdlContextHandle = *mut c_void;
pub(super) type AdlMallocCallback = extern "system" fn(c_int) -> *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    fn GetProcessHeap() -> *mut c_void;
    fn HeapAlloc(h_heap: *mut c_void, dw_flags: u32, dw_bytes: usize) -> *mut c_void;
    fn HeapFree(h_heap: *mut c_void, dw_flags: u32, lp_mem: *mut c_void) -> i32;
}

pub(super) extern "system" fn adl_malloc(size: c_int) -> *mut c_void {
    if size <= 0 {
        return null_mut();
    }
    unsafe { HeapAlloc(GetProcessHeap(), 0x0000_0008, size as usize) }
}

pub(super) unsafe fn adl_free(ptr: *mut c_void) {
    if !ptr.is_null() {
        HeapFree(GetProcessHeap(), 0, ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct AdapterInfo {
    pub i_size: c_int,
    pub i_adapter_index: c_int,
    pub str_udid: [c_char; ADL_MAX_PATH],
    pub i_bus_number: c_int,
    pub i_device_number: c_int,
    pub i_function_number: c_int,
    pub i_vendor_id: c_int,
    pub str_adapter_name: [c_char; ADL_MAX_PATH],
    pub str_display_name: [c_char; ADL_MAX_PATH],
    pub i_present: c_int,
    pub i_exist: c_int,
    pub str_driver_path: [c_char; ADL_MAX_PATH],
    pub str_driver_path_ext: [c_char; ADL_MAX_PATH],
    pub str_pnp_string: [c_char; ADL_MAX_PATH],
    pub i_os_display_index: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct AdlMemoryInfo2 {
    pub i_memory_size: i64,
    pub str_memory_type: [c_char; ADL_MAX_PATH],
    pub i_memory_bandwidth: i64,
    pub i_hyper_memory_size: i64,
    pub i_invisible_memory_size: i64,
    pub i_visible_memory_size: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnParameterRange {
    pub i_mode: c_int,
    pub i_min: c_int,
    pub i_max: c_int,
    pub i_step: c_int,
    pub i_default: c_int,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnCapabilities {
    pub i_max_perf_levels: c_int,
    pub s_engine_clock_range: AdlOdnParameterRange,
    pub s_memory_clock_range: AdlOdnParameterRange,
    pub s_vddc_range: AdlOdnParameterRange,
    pub power: AdlOdnParameterRange,
    pub power_tune_temperature: AdlOdnParameterRange,
    pub fan_temperature: AdlOdnParameterRange,
    pub fan_speed: AdlOdnParameterRange,
    pub minimum_performance_clock: AdlOdnParameterRange,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnCapabilitiesX2 {
    pub i_max_perf_levels: c_int,
    pub i_flags: c_int,
    pub s_engine_clock_range: AdlOdnParameterRange,
    pub s_memory_clock_range: AdlOdnParameterRange,
    pub s_vddc_range: AdlOdnParameterRange,
    pub power: AdlOdnParameterRange,
    pub power_tune_temperature: AdlOdnParameterRange,
    pub fan_temperature: AdlOdnParameterRange,
    pub fan_speed: AdlOdnParameterRange,
    pub minimum_performance_clock: AdlOdnParameterRange,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnPerformanceLevel {
    pub i_clock: c_int,
    pub i_vddc: c_int,
    pub i_enabled: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct AdlOdnPerformanceLevelsBuf {
    pub i_size: c_int,
    pub i_mode: c_int,
    pub i_number_of_performance_levels: c_int,
    pub a_levels: [AdlOdnPerformanceLevel; MAX_ODN_LEVELS],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnPerformanceLevelX2 {
    pub i_clock: c_int,
    pub i_vddc: c_int,
    pub i_enabled: c_int,
    pub i_control: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct AdlOdnPerformanceLevelsX2Buf {
    pub i_size: c_int,
    pub i_mode: c_int,
    pub i_number_of_performance_levels: c_int,
    pub a_levels: [AdlOdnPerformanceLevelX2; MAX_ODN_LEVELS],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnFanControl {
    pub i_mode: c_int,
    pub i_fan_control_mode: c_int,
    pub i_current_fan_speed_mode: c_int,
    pub i_current_fan_speed: c_int,
    pub i_target_fan_speed: c_int,
    pub i_target_temperature: c_int,
    pub i_min_performance_clock: c_int,
    pub i_min_fan_limit: c_int,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnPowerLimitSetting {
    pub i_mode: c_int,
    pub i_tdp_limit: c_int,
    pub i_max_operating_temperature: c_int,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnPerformanceStatus {
    pub i_core_clock: c_int,
    pub i_memory_clock: c_int,
    pub i_dcef_clock: c_int,
    pub i_gfx_clock: c_int,
    pub i_uvd_clock: c_int,
    pub i_vce_clock: c_int,
    pub i_gpu_activity_percent: c_int,
    pub i_current_core_perf_level: c_int,
    pub i_current_memory_perf_level: c_int,
    pub i_current_dcef_perf_level: c_int,
    pub i_current_gfx_perf_level: c_int,
    pub i_uvd_perf_level: c_int,
    pub i_vce_perf_level: c_int,
    pub i_current_bus_speed: c_int,
    pub i_current_bus_lanes: c_int,
    pub i_maximum_bus_lanes: c_int,
    pub i_vddc: c_int,
    pub i_vddci: c_int,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOdnExtSingleInitSetting {
    pub mode: c_int,
    pub min_value: c_int,
    pub max_value: c_int,
    pub step: c_int,
    pub default_value: c_int,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlSingleSensorData {
    pub supported: c_int,
    pub value: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct AdlPmLogDataOutput {
    pub size: c_int,
    pub sensors: [AdlSingleSensorData; 256],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlFanSpeedValue {
    pub i_size: c_int,
    pub i_speed_type: c_int,
    pub i_fan_speed: c_int,
    pub i_flags: c_int,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct AdlOd6FanSpeedInfo {
    pub i_speed_type: c_int,
    pub i_fan_speed_percent: c_int,
    pub i_fan_speed_rpm: c_int,
    pub i_ext_value: c_int,
    pub i_ext_mask: c_int,
}

pub(super) type FnDestroy = extern "C" fn(AdlContextHandle) -> c_int;
pub(super) type FnNumAdapters = extern "C" fn(AdlContextHandle, *mut c_int) -> c_int;
pub(super) type FnAdapterInfo = extern "C" fn(AdlContextHandle, *mut AdapterInfo, c_int) -> c_int;
pub(super) type FnOverdriveCaps =
    extern "C" fn(AdlContextHandle, c_int, *mut c_int, *mut c_int, *mut c_int) -> c_int;
pub(super) type FnMemInfo2 = extern "C" fn(AdlContextHandle, c_int, *mut AdlMemoryInfo2) -> c_int;
pub(super) type FnVramUsage = extern "C" fn(AdlContextHandle, c_int, *mut c_int) -> c_int;
pub(super) type FnCapsX2 = extern "C" fn(AdlContextHandle, c_int, *mut AdlOdnCapabilitiesX2) -> c_int;
pub(super) type FnCaps = extern "C" fn(AdlContextHandle, c_int, *mut AdlOdnCapabilities) -> c_int;
pub(super) type FnClocksX2 =
    extern "C" fn(AdlContextHandle, c_int, *mut AdlOdnPerformanceLevelsX2Buf) -> c_int;
pub(super) type FnClocks = extern "C" fn(AdlContextHandle, c_int, *mut AdlOdnPerformanceLevelsBuf) -> c_int;
pub(super) type FnMemTimingGet = extern "C" fn(
    AdlContextHandle,
    c_int,
    *mut c_int,
    *mut c_int,
    *mut c_int,
    *mut c_int,
    *mut *mut c_int,
) -> c_int;
pub(super) type FnMemTimingSet = extern "C" fn(AdlContextHandle, c_int, c_int) -> c_int;
pub(super) type FnFan = extern "C" fn(AdlContextHandle, c_int, *mut AdlOdnFanControl) -> c_int;
pub(super) type FnZeroRpmGet =
    extern "C" fn(AdlContextHandle, c_int, *mut c_int, *mut c_int, *mut c_int) -> c_int;
pub(super) type FnZeroRpmSet = extern "C" fn(AdlContextHandle, c_int, c_int) -> c_int;
pub(super) type FnSettingsExtGet = extern "C" fn(
    AdlContextHandle,
    c_int,
    *mut c_int,
    *mut c_int,
    *mut *mut AdlOdnExtSingleInitSetting,
    *mut *mut c_int,
) -> c_int;
pub(super) type FnSettingsExtSet =
    extern "C" fn(AdlContextHandle, c_int, c_int, *const c_int, *const c_int) -> c_int;
pub(super) type FnPowerLimit = extern "C" fn(AdlContextHandle, c_int, *mut AdlOdnPowerLimitSetting) -> c_int;
pub(super) type FnPerfStatus = extern "C" fn(AdlContextHandle, c_int, *mut AdlOdnPerformanceStatus) -> c_int;
pub(super) type FnTemp = extern "C" fn(AdlContextHandle, c_int, c_int, *mut c_int) -> c_int;
pub(super) type FnCurrentPower = extern "C" fn(AdlContextHandle, c_int, c_int, *mut c_int) -> c_int;
pub(super) type FnThrottle = extern "C" fn(AdlContextHandle, c_int, *mut c_int, *mut c_int) -> c_int;
pub(super) type FnPmLog = extern "C" fn(AdlContextHandle, c_int, *mut AdlPmLogDataOutput) -> c_int;
pub(super) type FnOd5FanSpeedGet =
    extern "C" fn(AdlContextHandle, c_int, c_int, *mut AdlFanSpeedValue) -> c_int;
pub(super) type FnOd6FanSpeedGet =
    extern "C" fn(AdlContextHandle, c_int, *mut AdlOd6FanSpeedInfo) -> c_int;

pub(super) fn cstr_to_string(buf: &[c_char]) -> String {
    unsafe { CStr::from_ptr(buf.as_ptr()) }
        .to_string_lossy()
        .trim()
        .to_string()
}

pub(super) unsafe fn load_opt<T: Copy>(lib: &Library, name: &[u8]) -> Option<T> {
    lib.get::<T>(name).ok().map(|sym| *sym)
}

pub(super) fn range_to_bounds(r: AdlOdnParameterRange, div: i32) -> ParamBounds {
    ParamBounds {
        min: r.i_min / div,
        max: r.i_max / div,
        step: (r.i_step / div).max(1),
        default: r.i_default / div,
    }
}