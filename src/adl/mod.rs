mod ffi;

use crate::models::{EditableProfile, FanPoint, GpuDevice, GpuSnapshot, PState, ParamBounds};
use ffi::*;
use libloading::{Library, Symbol};
use std::collections::HashSet;
use std::ffi::c_int;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

pub struct AdlSession {
    _lib: Library,
    ctx: AdlContextHandle,
    fn_destroy: FnDestroy,
    fn_mem_info2: Option<FnMemInfo2>,
    fn_vram_usage: Option<FnVramUsage>,
    fn_caps_x2: Option<FnCapsX2>,
    fn_caps: Option<FnCaps>,
    fn_sys_clocks_x2_get: Option<FnClocksX2>,
    fn_sys_clocks_x2_set: Option<FnClocksX2>,
    fn_sys_clocks_get: Option<FnClocks>,
    fn_sys_clocks_set: Option<FnClocks>,
    fn_mem_clocks_x2_get: Option<FnClocksX2>,
    fn_mem_clocks_x2_set: Option<FnClocksX2>,
    fn_mem_clocks_get: Option<FnClocks>,
    fn_mem_clocks_set: Option<FnClocks>,
    fn_mem_timing_get: Option<FnMemTimingGet>,
    fn_mem_timing_set: Option<FnMemTimingSet>,
    fn_fan_get: Option<FnFan>,
    fn_fan_set: Option<FnFan>,
    fn_zero_rpm_get: Option<FnZeroRpmGet>,
    fn_zero_rpm_set: Option<FnZeroRpmSet>,
    fn_settings_ext_get: Option<FnSettingsExtGet>,
    fn_settings_ext_set: Option<FnSettingsExtSet>,
    fn_power_limit_get: Option<FnPowerLimit>,
    fn_power_limit_set: Option<FnPowerLimit>,
    fn_perf_status: Option<FnPerfStatus>,
    fn_temp: Option<FnTemp>,
    fn_current_power: Option<FnCurrentPower>,
    fn_throttle: Option<FnThrottle>,
    fn_pmlog: Option<FnPmLog>,
    fn_od5_fan_get: Option<FnOd5FanSpeedGet>,
    fn_od6_fan_get: Option<FnOd6FanSpeedGet>,
    pub gpus: Vec<GpuDevice>,
}

impl Drop for AdlSession {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            (self.fn_destroy)(self.ctx);
            self.ctx = null_mut();
        }
    }
}

impl AdlSession {
    pub fn new() -> Result<Self, String> {
        unsafe {
            let lib = Library::new("atiadlxx.dll")
                .or_else(|_| Library::new("atiadlxy.dll"))
                .map_err(|e| format!("Failed to load AMD ADL DLL (atiadlxx.dll): {}", e))?;

            let fn_create: Symbol<
                extern "C" fn(AdlMallocCallback, c_int, *mut AdlContextHandle) -> c_int,
            > = lib
                .get(b"ADL2_Main_Control_Create\0")
                .map_err(|e| format!("Missing ADL2_Main_Control_Create: {}", e))?;

            let fn_destroy: FnDestroy = *lib
                .get(b"ADL2_Main_Control_Destroy\0")
                .map_err(|e| format!("Missing ADL2_Main_Control_Destroy: {}", e))?;
            let fn_num_adapters: FnNumAdapters = *lib
                .get(b"ADL2_Adapter_NumberOfAdapters_Get\0")
                .map_err(|e| format!("Missing ADL2_Adapter_NumberOfAdapters_Get: {}", e))?;
            let fn_adapter_info: FnAdapterInfo = *lib
                .get(b"ADL2_Adapter_AdapterInfo_Get\0")
                .map_err(|e| format!("Missing ADL2_Adapter_AdapterInfo_Get: {}", e))?;
            let fn_od_caps: FnOverdriveCaps = *lib
                .get(b"ADL2_Overdrive_Caps\0")
                .map_err(|e| format!("Missing ADL2_Overdrive_Caps: {}", e))?;

            let mut ctx: AdlContextHandle = null_mut();
            let rc = fn_create(adl_malloc, 0, &mut ctx);
            if rc != ADL_OK {
                return Err(format!("ADL2_Main_Control_Create failed (code {})", rc));
            }

            let mut session = Self {
                fn_destroy,
                fn_mem_info2: load_opt(&lib, b"ADL2_Adapter_MemoryInfo2_Get\0"),
                fn_vram_usage: load_opt(&lib, b"ADL2_Adapter_DedicatedVRAMUsage_Get\0"),
                fn_caps_x2: load_opt(&lib, b"ADL2_OverdriveN_CapabilitiesX2_Get\0"),
                fn_caps: load_opt(&lib, b"ADL2_OverdriveN_Capabilities_Get\0"),
                fn_sys_clocks_x2_get: load_opt(&lib, b"ADL2_OverdriveN_SystemClocksX2_Get\0"),
                fn_sys_clocks_x2_set: load_opt(&lib, b"ADL2_OverdriveN_SystemClocksX2_Set\0"),
                fn_sys_clocks_get: load_opt(&lib, b"ADL2_OverdriveN_SystemClocks_Get\0"),
                fn_sys_clocks_set: load_opt(&lib, b"ADL2_OverdriveN_SystemClocks_Set\0"),
                fn_mem_clocks_x2_get: load_opt(&lib, b"ADL2_OverdriveN_MemoryClocksX2_Get\0"),
                fn_mem_clocks_x2_set: load_opt(&lib, b"ADL2_OverdriveN_MemoryClocksX2_Set\0"),
                fn_mem_clocks_get: load_opt(&lib, b"ADL2_OverdriveN_MemoryClocks_Get\0"),
                fn_mem_clocks_set: load_opt(&lib, b"ADL2_OverdriveN_MemoryClocks_Set\0"),
                fn_mem_timing_get: load_opt(&lib, b"ADL2_OverdriveN_MemoryTimingLevel_Get\0"),
                fn_mem_timing_set: load_opt(&lib, b"ADL2_OverdriveN_MemoryTimingLevel_Set\0"),
                fn_fan_get: load_opt(&lib, b"ADL2_OverdriveN_FanControl_Get\0"),
                fn_fan_set: load_opt(&lib, b"ADL2_OverdriveN_FanControl_Set\0"),
                fn_zero_rpm_get: load_opt(&lib, b"ADL2_OverdriveN_ZeroRPMFan_Get\0"),
                fn_zero_rpm_set: load_opt(&lib, b"ADL2_OverdriveN_ZeroRPMFan_Set\0"),
                fn_settings_ext_get: load_opt(&lib, b"ADL2_OverdriveN_SettingsExt_Get\0"),
                fn_settings_ext_set: load_opt(&lib, b"ADL2_OverdriveN_SettingsExt_Set\0"),
                fn_power_limit_get: load_opt(&lib, b"ADL2_OverdriveN_PowerLimit_Get\0"),
                fn_power_limit_set: load_opt(&lib, b"ADL2_OverdriveN_PowerLimit_Set\0"),
                fn_perf_status: load_opt(&lib, b"ADL2_OverdriveN_PerformanceStatus_Get\0"),
                fn_temp: load_opt(&lib, b"ADL2_OverdriveN_Temperature_Get\0"),
                fn_current_power: load_opt(&lib, b"ADL2_Overdrive6_CurrentPower_Get\0"),
                fn_throttle: load_opt(&lib, b"ADL2_OverdriveN_ThrottleNotification_Get\0"),
                fn_pmlog: load_opt(&lib, b"ADL2_New_QueryPMLogData_Get\0"),
                fn_od5_fan_get: load_opt(&lib, b"ADL2_Overdrive5_FanSpeed_Get\0"),
                fn_od6_fan_get: load_opt(&lib, b"ADL2_Overdrive6_FanSpeed_Get\0"),
                _lib: lib,
                ctx,
                gpus: Vec::new(),
            };

            let mut num_adapters: c_int = 0;
            fn_num_adapters(session.ctx, &mut num_adapters);
            let mut adapters = vec![zeroed::<AdapterInfo>(); num_adapters.max(0) as usize];
            for item in &mut adapters {
                item.i_size = size_of::<AdapterInfo>() as c_int;
            }
            if num_adapters > 0 {
                let bytes = (num_adapters as usize * size_of::<AdapterInfo>()) as c_int;
                fn_adapter_info(session.ctx, adapters.as_mut_ptr(), bytes);
            }

            let mut ordered: Vec<&AdapterInfo> = adapters.iter().collect();
            ordered.sort_by_key(|a| if a.i_present != 0 { 0 } else { 1 });

            let mut seen_bdf = HashSet::new();
            for info in ordered {
                let is_amd = info.i_vendor_id == AMD_VENDOR_ID_DEC
                    || info.i_vendor_id == AMD_VENDOR_ID_HEX;
                if !is_amd || (info.i_exist == 0 && info.i_present == 0) {
                    continue;
                }
                let bdf = (info.i_bus_number, info.i_device_number, info.i_function_number);
                if !seen_bdf.insert(bdf) {
                    continue;
                }

                let idx = info.i_adapter_index;
                let (mut supported, mut enabled, mut od_version) = (0, 0, 0);
                let _ = (supported, enabled);
                fn_od_caps(session.ctx, idx, &mut supported, &mut enabled, &mut od_version);

                let (mut memory_type, mut vram_total_mb) = (String::from("Unknown"), 0);
                if let Some(f) = session.fn_mem_info2 {
                    let mut mem: AdlMemoryInfo2 = zeroed();
                    if f(session.ctx, idx, &mut mem) == ADL_OK {
                        memory_type = cstr_to_string(&mem.str_memory_type);
                        vram_total_mb = mem.i_memory_size / (1024 * 1024);
                    }
                }

                session.gpus.push(GpuDevice {
                    adapter_index: idx,
                    name: cstr_to_string(&info.str_adapter_name),
                    bdf,
                    od_version,
                    memory_type,
                    vram_total_mb,
                });
            }

            if session.gpus.is_empty() {
                return Err("No active AMD GPUs found via ADL.".to_string());
            }

            Ok(session)
        }
    }

    unsafe fn max_perf_levels(&self, idx: c_int) -> usize {
        if let Some(f) = self.fn_caps_x2 {
            let mut caps = AdlOdnCapabilitiesX2::default();
            if f(self.ctx, idx, &mut caps) == ADL_OK && caps.i_max_perf_levels > 0 {
                return (caps.i_max_perf_levels as usize).min(MAX_ODN_LEVELS);
            }
        }
        if let Some(f) = self.fn_caps {
            let mut caps = AdlOdnCapabilities::default();
            if f(self.ctx, idx, &mut caps) == ADL_OK && caps.i_max_perf_levels > 0 {
                return (caps.i_max_perf_levels as usize).min(MAX_ODN_LEVELS);
            }
        }
        8
    }

    pub fn poll(&self, gpu: &GpuDevice) -> GpuSnapshot {
        let mut snap = GpuSnapshot::default();
        let idx = gpu.adapter_index;

        unsafe {
            let mut max_levels: usize = 8;
            let mut got_caps = false;
            if let Some(f) = self.fn_caps_x2 {
                let mut caps = AdlOdnCapabilitiesX2::default();
                if f(self.ctx, idx, &mut caps) == ADL_OK {
                    if caps.i_max_perf_levels > 0 {
                        max_levels = (caps.i_max_perf_levels as usize).min(MAX_ODN_LEVELS);
                    }
                    snap.ranges.gpu_clock_mhz = range_to_bounds(caps.s_engine_clock_range, 100);
                    snap.ranges.mem_clock_mhz = range_to_bounds(caps.s_memory_clock_range, 100);
                    snap.ranges.vddc_mv = range_to_bounds(caps.s_vddc_range, 1);
                    snap.ranges.power_pct = range_to_bounds(caps.power, 1);
                    snap.ranges.max_temp_c = range_to_bounds(caps.power_tune_temperature, 1);
                    snap.ranges.fan_temp_c = range_to_bounds(caps.fan_temperature, 1);
                    snap.ranges.fan_speed_pct = range_to_bounds(caps.fan_speed, 1);
                    let ac_div = if caps.minimum_performance_clock.i_max >= 10_000 {
                        100
                    } else {
                        1
                    };
                    snap.ranges.acoustic_mhz =
                        range_to_bounds(caps.minimum_performance_clock, ac_div);
                    got_caps = true;
                }
            }
            if !got_caps {
                if let Some(f) = self.fn_caps {
                    let mut caps = AdlOdnCapabilities::default();
                    if f(self.ctx, idx, &mut caps) == ADL_OK {
                        if caps.i_max_perf_levels > 0 {
                            max_levels = (caps.i_max_perf_levels as usize).min(MAX_ODN_LEVELS);
                        }
                        snap.ranges.gpu_clock_mhz = range_to_bounds(caps.s_engine_clock_range, 100);
                        snap.ranges.mem_clock_mhz = range_to_bounds(caps.s_memory_clock_range, 100);
                        snap.ranges.vddc_mv = range_to_bounds(caps.s_vddc_range, 1);
                        snap.ranges.power_pct = range_to_bounds(caps.power, 1);
                        snap.ranges.max_temp_c = range_to_bounds(caps.power_tune_temperature, 1);
                        snap.ranges.fan_temp_c = range_to_bounds(caps.fan_temperature, 1);
                        snap.ranges.fan_speed_pct = range_to_bounds(caps.fan_speed, 1);
                        let ac_div = if caps.minimum_performance_clock.i_max >= 10_000 {
                            100
                        } else {
                            1
                        };
                        snap.ranges.acoustic_mhz =
                            range_to_bounds(caps.minimum_performance_clock, ac_div);
                    }
                }
            }

            // GPU P-States
            if let Some(f) = self.fn_sys_clocks_x2_get {
                let mut buf: AdlOdnPerformanceLevelsX2Buf = zeroed();
                buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevelX2>()) as c_int;
                buf.i_number_of_performance_levels = max_levels as c_int;
                if f(self.ctx, idx, &mut buf) == ADL_OK {
                    let n = (buf.i_number_of_performance_levels as usize).min(MAX_ODN_LEVELS);
                    for p in 0..n {
                        let l = buf.a_levels[p];
                        if l.i_clock == 0 && l.i_vddc == 0 {
                            continue;
                        }
                        snap.profile.gpu_pstates.push(PState {
                            level: p,
                            clock_mhz: l.i_clock / 100,
                            mv: l.i_vddc,
                            enabled: l.i_enabled != 0,
                            controllable: l.i_control != 0,
                        });
                    }
                }
            }
            if snap.profile.gpu_pstates.is_empty() {
                if let Some(f) = self.fn_sys_clocks_get {
                    let mut buf: AdlOdnPerformanceLevelsBuf = zeroed();
                    buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevel>()) as c_int;
                    buf.i_number_of_performance_levels = max_levels as c_int;
                    if f(self.ctx, idx, &mut buf) == ADL_OK {
                        let n = (buf.i_number_of_performance_levels as usize).min(MAX_ODN_LEVELS);
                        for p in 0..n {
                            let l = buf.a_levels[p];
                            if l.i_clock == 0 && l.i_vddc == 0 {
                                continue;
                            }
                            snap.profile.gpu_pstates.push(PState {
                                level: p,
                                clock_mhz: l.i_clock / 100,
                                mv: l.i_vddc,
                                enabled: l.i_enabled != 0,
                                controllable: true,
                            });
                        }
                    }
                }
            }

            // Memory P-States
            if let Some(f) = self.fn_mem_clocks_x2_get {
                let mut buf: AdlOdnPerformanceLevelsX2Buf = zeroed();
                buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevelX2>()) as c_int;
                buf.i_number_of_performance_levels = max_levels as c_int;
                if f(self.ctx, idx, &mut buf) == ADL_OK {
                    let n = (buf.i_number_of_performance_levels as usize).min(MAX_ODN_LEVELS);
                    for p in 0..n {
                        let l = buf.a_levels[p];
                        if l.i_clock == 0 && l.i_vddc == 0 {
                            continue;
                        }
                        snap.profile.mem_pstates.push(PState {
                            level: p,
                            clock_mhz: l.i_clock / 100,
                            mv: l.i_vddc,
                            enabled: l.i_enabled != 0,
                            controllable: l.i_control != 0,
                        });
                    }
                }
            }
            if snap.profile.mem_pstates.is_empty() {
                if let Some(f) = self.fn_mem_clocks_get {
                    let mut buf: AdlOdnPerformanceLevelsBuf = zeroed();
                    buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevel>()) as c_int;
                    buf.i_number_of_performance_levels = max_levels as c_int;
                    if f(self.ctx, idx, &mut buf) == ADL_OK {
                        let n = (buf.i_number_of_performance_levels as usize).min(MAX_ODN_LEVELS);
                        for p in 0..n {
                            let l = buf.a_levels[p];
                            if l.i_clock == 0 && l.i_vddc == 0 {
                                continue;
                            }
                            snap.profile.mem_pstates.push(PState {
                                level: p,
                                clock_mhz: l.i_clock / 100,
                                mv: l.i_vddc,
                                enabled: l.i_enabled != 0,
                                controllable: true,
                            });
                        }
                    }
                }
            }

            if let Some(f) = self.fn_mem_timing_get {
                let (mut support, mut current, mut default, mut num_lvls) = (0, 0, 0, 0);
                let mut lvl_list: *mut c_int = null_mut();
                if f(
                    self.ctx,
                    idx,
                    &mut support,
                    &mut current,
                    &mut default,
                    &mut num_lvls,
                    &mut lvl_list,
                ) == ADL_OK
                    && support != 0
                {
                    snap.profile.timing_level = Some(current);
                    snap.timing_default = Some(default);
                    if !lvl_list.is_null() && num_lvls > 0 {
                        snap.ranges.timing_levels =
                            std::slice::from_raw_parts(lvl_list, num_lvls as usize).to_vec();
                    }
                }
                adl_free(lvl_list.cast());
            }

            if let Some(f) = self.fn_fan_get {
                let mut fan = AdlOdnFanControl::default();
                if f(self.ctx, idx, &mut fan) == ADL_OK {
                    if fan.i_current_fan_speed_mode == 1 && fan.i_current_fan_speed <= 100 {
                        snap.fan_pct = Some(fan.i_current_fan_speed);
                    } else {
                        snap.fan_rpm = Some(fan.i_current_fan_speed);
                    }
                    snap.profile.fan_target_temp = Some(fan.i_target_temperature);
                    snap.profile.fan_min_limit = Some(fan.i_min_fan_limit);
                    let ac = if fan.i_min_performance_clock >= 10_000 {
                        fan.i_min_performance_clock / 100
                    } else {
                        fan.i_min_performance_clock
                    };
                    snap.profile.acoustic_limit_mhz = Some(ac);
                }
            }

            if let Some(f) = self.fn_zero_rpm_get {
                let (mut support, mut current, mut default) = (0, 0, 0);
                let _ = default;
                if f(self.ctx, idx, &mut support, &mut current, &mut default) == ADL_OK
                    && support != 0
                {
                    snap.profile.zero_rpm = Some(current != 0);
                }
            }

            if let Some(f) = self.fn_settings_ext_get {
                let (mut ext_caps, mut num_features) = (0, ODN_COUNT);
                let mut init_list: *mut AdlOdnExtSingleInitSetting = null_mut();
                let mut cur_list: *mut c_int = null_mut();
                if f(
                    self.ctx,
                    idx,
                    &mut ext_caps,
                    &mut num_features,
                    &mut init_list,
                    &mut cur_list,
                ) == ADL_OK
                    && num_features > 0
                    && !cur_list.is_null()
                {
                    let cur = std::slice::from_raw_parts(cur_list, num_features as usize);
                    if snap.profile.zero_rpm.is_none() && cur.len() > ODN_EXT_FAN_ZERO_RPM {
                        snap.profile.zero_rpm = Some(cur[ODN_EXT_FAN_ZERO_RPM] != 0);
                    }
                    if cur.len() >= ODN_EXT_FAN_CURVE_TEMP_1 + 10 {
                        for p in 0..5 {
                            snap.profile.fan_curve.push(FanPoint {
                                level: p,
                                temp_c: cur[ODN_EXT_FAN_CURVE_TEMP_1 + p * 2],
                                speed_pct: cur[ODN_EXT_FAN_CURVE_TEMP_1 + p * 2 + 1],
                            });
                        }
                    }
                    if !init_list.is_null() && num_features as usize >= ODN_EXT_FAN_CURVE_TEMP_1 + 2
                    {
                        let init = std::slice::from_raw_parts(init_list, num_features as usize);
                        let t_init = init[ODN_EXT_FAN_CURVE_TEMP_1];
                        let s_init = init[ODN_EXT_FAN_CURVE_TEMP_1 + 1];
                        if t_init.max_value > t_init.min_value {
                            snap.ranges.fan_temp_c = ParamBounds {
                                min: t_init.min_value,
                                max: t_init.max_value,
                                step: t_init.step.max(1),
                                default: t_init.default_value,
                            };
                        }
                        if s_init.max_value > s_init.min_value {
                            snap.ranges.fan_speed_pct = ParamBounds {
                                min: s_init.min_value,
                                max: s_init.max_value,
                                step: s_init.step.max(1),
                                default: s_init.default_value,
                            };
                        }
                    }
                }
                adl_free(init_list.cast());
                adl_free(cur_list.cast());
            }

            if let Some(f) = self.fn_power_limit_get {
                let mut pwr = AdlOdnPowerLimitSetting::default();
                if f(self.ctx, idx, &mut pwr) == ADL_OK {
                    snap.profile.power_target_pct = Some(pwr.i_tdp_limit);
                    snap.profile.max_operating_temp = Some(pwr.i_max_operating_temperature);
                }
            }

            if let Some(f) = self.fn_perf_status {
                let mut st = AdlOdnPerformanceStatus::default();
                if f(self.ctx, idx, &mut st) == ADL_OK {
                    snap.core_clock_mhz = st.i_core_clock as f64 / 100.0;
                    snap.mem_clock_mhz = st.i_memory_clock as f64 / 100.0;
                    snap.gpu_load_pct = st.i_gpu_activity_percent;
                    snap.active_core_pstate = st.i_current_core_perf_level;
                    snap.active_mem_pstate = st.i_current_memory_perf_level;
                    snap.vddc_mv = st.i_vddc;
                    if st.i_vddci > 0 {
                        snap.mem_mv = Some(st.i_vddci);
                    }
                    snap.pcie_lanes = st.i_current_bus_lanes;
                    snap.pcie_max_lanes = st.i_maximum_bus_lanes;
                    snap.pcie_speed_mts = st.i_current_bus_speed;
                }
            }

            // Resolve active GPU P-state by matching live core clock against enabled states
            if snap.core_clock_mhz > 0.0 && !snap.profile.gpu_pstates.is_empty() {
                if let Some(best) = snap
                    .profile
                    .gpu_pstates
                    .iter()
                    .filter(|p| p.enabled)
                    .min_by_key(|p| (p.clock_mhz - snap.core_clock_mhz.round() as i32).abs())
                {
                    snap.active_core_pstate = best.level as i32;
                }
            }

            // Resolve active Memory P-state against enabled states (Vega reports 0 when P0-P2 are OFF)
            if snap.mem_clock_mhz > 0.0 && !snap.profile.mem_pstates.is_empty() {
                if let Some(best) = snap
                    .profile
                    .mem_pstates
                    .iter()
                    .filter(|p| p.enabled)
                    .min_by_key(|p| (p.clock_mhz - snap.mem_clock_mhz.round() as i32).abs())
                {
                    snap.active_mem_pstate = best.level as i32;
                }
            }

            if let Some(f) = self.fn_pmlog {
                let mut pm: AdlPmLogDataOutput = zeroed();
                pm.size = size_of::<AdlPmLogDataOutput>() as c_int;
                if f(self.ctx, idx, &mut pm) == ADL_OK {
                    let get_pm = |id: usize| -> Option<i32> {
                        let s = pm.sensors[id];
                        if s.supported != 0 {
                            Some(s.value)
                        } else {
                            None
                        }
                    };
                    if let Some(v) = get_pm(PMLOG_TEMP_EDGE).filter(|&v| v > 0) {
                        snap.temp_edge_c = Some(v as f64);
                    }
                    if let Some(v) = get_pm(PMLOG_TEMP_HOTSPOT).filter(|&v| v > 0) {
                        snap.temp_hotspot_c = Some(v as f64);
                    }
                    if let Some(v) = get_pm(PMLOG_TEMP_MEM).filter(|&v| v > 0) {
                        snap.temp_hbm_c = Some(v as f64);
                    }
                    if let Some(v) = get_pm(PMLOG_TEMP_VRVDDC).filter(|&v| v > 0) {
                        snap.temp_vrm_core_c = Some(v as f64);
                    }
                    if let Some(v) = get_pm(PMLOG_TEMP_VRMVDD).filter(|&v| v > 0) {
                        snap.temp_vrm_mem_c = Some(v as f64);
                    }
                    if let Some(v) = get_pm(PMLOG_TEMP_VRSOC).filter(|&v| v > 0) {
                        snap.temp_vrsoc_c = Some(v as f64);
                    }
                    if let Some(v) = get_pm(PMLOG_FAN_RPM) {
                        snap.fan_rpm = Some(v);
                    }
                    if let Some(v) = get_pm(PMLOG_FAN_PCT) {
                        snap.fan_pct = Some(v);
                    }
                    if let Some(v) = get_pm(PMLOG_ASIC_POWER).filter(|&v| v >= 0) {
                        snap.power_total_w = Some(v as f64);
                    }
                    if let Some(v) = get_pm(PMLOG_GFX_POWER).filter(|&v| v >= 0) {
                        snap.power_chip_w = Some(v as f64);
                    }
                    if snap.mem_mv.is_none() {
                        snap.mem_mv = get_pm(PMLOG_MEM_VOLTAGE).filter(|&v| v > 0);
                    }
                    if snap.vddc_mv == 0 {
                        if let Some(v) = get_pm(PMLOG_GFX_VOLTAGE).filter(|&v| v > 0) {
                            snap.vddc_mv = v;
                        }
                    }
                    if snap.gpu_load_pct == 0 {
                        if let Some(v) = get_pm(PMLOG_ACTIVITY_GFX) {
                            snap.gpu_load_pct = v;
                        }
                    }
                }
            }

            // Overdrive5 FanSpeed fallback (provides exact PWM % on Vega 64 when PMLog omits it)
            if snap.fan_pct.is_none() || (snap.fan_pct == Some(0) && snap.fan_rpm.unwrap_or(0) > 0)
            {
                if let Some(f) = self.fn_od5_fan_get {
                    let mut fv = AdlFanSpeedValue {
                        i_size: size_of::<AdlFanSpeedValue>() as c_int,
                        i_speed_type: ADL_FANCTRL_SPEED_TYPE_PERCENT,
                        i_fan_speed: 0,
                        i_flags: 0,
                    };
                    if f(self.ctx, idx, 0, &mut fv) == ADL_OK {
                        snap.fan_pct = Some(fv.i_fan_speed);
                    }
                }
            }
            if snap.fan_rpm.is_none() {
                if let Some(f) = self.fn_od5_fan_get {
                    let mut fv = AdlFanSpeedValue {
                        i_size: size_of::<AdlFanSpeedValue>() as c_int,
                        i_speed_type: ADL_FANCTRL_SPEED_TYPE_RPM,
                        i_fan_speed: 0,
                        i_flags: 0,
                    };
                    if f(self.ctx, idx, 0, &mut fv) == ADL_OK {
                        snap.fan_rpm = Some(fv.i_fan_speed);
                    }
                }
            }

            // Overdrive6 FanSpeed secondary fallback
            if snap.fan_pct.is_none() || (snap.fan_pct == Some(0) && snap.fan_rpm.unwrap_or(0) > 0)
            {
                if let Some(f) = self.fn_od6_fan_get {
                    let mut fs = AdlOd6FanSpeedInfo::default();
                    if f(self.ctx, idx, &mut fs) == ADL_OK {
                        if (fs.i_speed_type & ADL_FANCTRL_SPEED_TYPE_PERCENT) != 0 {
                            snap.fan_pct = Some(fs.i_fan_speed_percent);
                        }
                        if snap.fan_rpm.is_none()
                            && (fs.i_speed_type & ADL_FANCTRL_SPEED_TYPE_RPM) != 0
                        {
                            snap.fan_rpm = Some(fs.i_fan_speed_rpm);
                        }
                    }
                }
            }

            if let Some(f) = self.fn_temp {
                let read_temp = |t_type: c_int| -> Option<f64> {
                    let mut val: c_int = 0;
                    if f(self.ctx, idx, t_type, &mut val) == ADL_OK && val > 0 {
                        if val > 200 {
                            Some(val as f64 / 1000.0)
                        } else {
                            Some(val as f64)
                        }
                    } else {
                        None
                    }
                };
                if snap.temp_edge_c.is_none() {
                    snap.temp_edge_c = read_temp(1);
                }
                if snap.temp_hbm_c.is_none() {
                    snap.temp_hbm_c = read_temp(2);
                }
                if snap.temp_vrm_core_c.is_none() {
                    snap.temp_vrm_core_c = read_temp(3);
                }
                if snap.temp_vrm_mem_c.is_none() {
                    snap.temp_vrm_mem_c = read_temp(4);
                }
                if snap.temp_hotspot_c.is_none() {
                    snap.temp_hotspot_c = read_temp(7);
                }
            }

            if snap.power_total_w.is_none() || snap.power_chip_w.is_none() {
                if let Some(f) = self.fn_current_power {
                    if snap.power_total_w.is_none() {
                        let mut total_raw: c_int = 0;
                        if f(self.ctx, idx, 0, &mut total_raw) == ADL_OK && total_raw >= 0 {
                            snap.power_total_w = Some(total_raw as f64 / 256.0);
                        }
                    }
                    if snap.power_chip_w.is_none() {
                        let mut chip_raw: c_int = 0;
                        if f(self.ctx, idx, 3, &mut chip_raw) == ADL_OK && chip_raw >= 0 {
                            snap.power_chip_w = Some(chip_raw as f64 / 256.0);
                        }
                    }
                }
            }

            if let Some(f) = self.fn_vram_usage {
                let mut used_mb: c_int = 0;
                if f(self.ctx, idx, &mut used_mb) == ADL_OK && used_mb >= 0 {
                    snap.vram_used_mb = Some(used_mb as i64);
                }
            }

            if let Some(f) = self.fn_throttle {
                let (mut status, mut flags) = (0, 0);
                if f(self.ctx, idx, &mut status, &mut flags) == ADL_OK {
                    snap.throttled = Some(status != 0 || flags != 0);
                }
            }
        }

        snap
    }

    pub fn apply_profile(&self, gpu: &GpuDevice, prof: &EditableProfile) -> Result<String, String> {
        let idx = gpu.adapter_index;
        let mut errors = Vec::new();

        unsafe {
            let max_levels = self.max_perf_levels(idx);

            if !prof.gpu_pstates.is_empty() {
                if let (Some(f_get), Some(f_set)) =
                    (self.fn_sys_clocks_x2_get, self.fn_sys_clocks_x2_set)
                {
                    let mut buf: AdlOdnPerformanceLevelsX2Buf = zeroed();
                    buf.i_size =
                        (12 + max_levels * size_of::<AdlOdnPerformanceLevelX2>()) as c_int;
                    buf.i_number_of_performance_levels = max_levels as c_int;
                    let _ = f_get(self.ctx, idx, &mut buf);
                    buf.i_mode = ODN_CONTROL_MANUAL;
                    for p in &prof.gpu_pstates {
                        if p.level < MAX_ODN_LEVELS {
                            buf.a_levels[p.level].i_clock = p.clock_mhz * 100;
                            buf.a_levels[p.level].i_vddc = p.mv;
                            buf.a_levels[p.level].i_enabled = if p.enabled { 1 } else { 0 };
                        }
                    }
                    let rc = f_set(self.ctx, idx, &mut buf);
                    if rc != ADL_OK {
                        errors.push(format!("GPU ClocksX2_Set (rc={})", rc));
                    }
                } else if let (Some(f_get), Some(f_set)) =
                    (self.fn_sys_clocks_get, self.fn_sys_clocks_set)
                {
                    let mut buf: AdlOdnPerformanceLevelsBuf = zeroed();
                    buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevel>()) as c_int;
                    buf.i_number_of_performance_levels = max_levels as c_int;
                    let _ = f_get(self.ctx, idx, &mut buf);
                    buf.i_mode = ODN_CONTROL_MANUAL;
                    for p in &prof.gpu_pstates {
                        if p.level < MAX_ODN_LEVELS {
                            buf.a_levels[p.level].i_clock = p.clock_mhz * 100;
                            buf.a_levels[p.level].i_vddc = p.mv;
                            buf.a_levels[p.level].i_enabled = if p.enabled { 1 } else { 0 };
                        }
                    }
                    let rc = f_set(self.ctx, idx, &mut buf);
                    if rc != ADL_OK {
                        errors.push(format!("GPU Clocks_Set (rc={})", rc));
                    }
                }
            }

            if !prof.mem_pstates.is_empty() {
                let mut mem_done = false;
                if let (Some(f_get), Some(f_set)) =
                    (self.fn_mem_clocks_x2_get, self.fn_mem_clocks_x2_set)
                {
                    let mut buf: AdlOdnPerformanceLevelsX2Buf = zeroed();
                    buf.i_size =
                        (12 + max_levels * size_of::<AdlOdnPerformanceLevelX2>()) as c_int;
                    buf.i_number_of_performance_levels = max_levels as c_int;
                    if f_get(self.ctx, idx, &mut buf) == ADL_OK {
                        buf.i_mode = ODN_CONTROL_MANUAL;
                        for p in &prof.mem_pstates {
                            if p.level < MAX_ODN_LEVELS && buf.a_levels[p.level].i_control != 0 {
                                buf.a_levels[p.level].i_clock = p.clock_mhz * 100;
                                buf.a_levels[p.level].i_vddc = p.mv;
                                buf.a_levels[p.level].i_enabled = if p.enabled { 1 } else { 0 };
                            }
                        }
                        let rc = f_set(self.ctx, idx, &mut buf);
                        if rc == ADL_OK {
                            mem_done = true;
                        } else if self.fn_mem_clocks_set.is_none() {
                            errors.push(format!("Mem ClocksX2_Set (rc={})", rc));
                        }
                    }
                }
                if !mem_done {
                    if let (Some(f_get), Some(f_set)) =
                        (self.fn_mem_clocks_get, self.fn_mem_clocks_set)
                    {
                        let mut buf: AdlOdnPerformanceLevelsBuf = zeroed();
                        buf.i_size =
                            (12 + max_levels * size_of::<AdlOdnPerformanceLevel>()) as c_int;
                        buf.i_number_of_performance_levels = max_levels as c_int;
                        let _ = f_get(self.ctx, idx, &mut buf);
                        buf.i_mode = ODN_CONTROL_MANUAL;
                        for p in &prof.mem_pstates {
                            if p.level < MAX_ODN_LEVELS && p.controllable {
                                buf.a_levels[p.level].i_clock = p.clock_mhz * 100;
                                buf.a_levels[p.level].i_vddc = p.mv;
                                buf.a_levels[p.level].i_enabled = if p.enabled { 1 } else { 0 };
                            }
                        }
                        let rc = f_set(self.ctx, idx, &mut buf);
                        if rc != ADL_OK {
                            errors.push(format!("Mem Clocks_Set (rc={})", rc));
                        }
                    }
                }
            }

            if let (Some(f), Some(lvl)) = (self.fn_mem_timing_set, prof.timing_level) {
                let rc = f(self.ctx, idx, lvl);
                if rc != ADL_OK {
                    errors.push(format!("MemoryTimingLevel_Set (rc={})", rc));
                }
            }

            // Fan Control: when a 5-point fan_curve is present, don't force legacy FanControl
            // into ODN_CONTROL_MANUAL (which locks fan speed to i_target_fan_speed).
            if let (Some(f_get), Some(f_set)) = (self.fn_fan_get, self.fn_fan_set) {
                let mut fan = AdlOdnFanControl::default();
                if f_get(self.ctx, idx, &mut fan) == ADL_OK {
                    let uses_10khz = fan.i_min_performance_clock >= 10_000;
                    let cur_ac = if uses_10khz {
                        fan.i_min_performance_clock / 100
                    } else {
                        fan.i_min_performance_clock
                    };
                    let changed = prof.acoustic_limit_mhz.map_or(false, |v| v != cur_ac)
                        || prof
                            .fan_target_temp
                            .map_or(false, |v| v != fan.i_target_temperature)
                        || prof.fan_min_limit.map_or(false, |v| v != fan.i_min_fan_limit);

                    if !prof.fan_curve.is_empty() && fan.i_mode == ODN_CONTROL_MANUAL {
                        fan.i_mode = ODN_CONTROL_DEFAULT;
                        if f_set(self.ctx, idx, &mut fan) != ADL_OK {
                            fan.i_mode = ODN_CONTROL_AUTO;
                            let _ = f_set(self.ctx, idx, &mut fan);
                        }
                        let _ = f_get(self.ctx, idx, &mut fan);
                    }

                    if changed || prof.fan_curve.is_empty() {
                        if prof.fan_curve.is_empty() {
                            fan.i_mode = ODN_CONTROL_MANUAL;
                        }
                        if let Some(ac) = prof.acoustic_limit_mhz {
                            fan.i_min_performance_clock = if uses_10khz { ac * 100 } else { ac };
                        }
                        if let Some(tt) = prof.fan_target_temp {
                            fan.i_target_temperature = tt;
                        }
                        if let Some(mf) = prof.fan_min_limit {
                            fan.i_min_fan_limit = mf;
                        }
                        let rc = f_set(self.ctx, idx, &mut fan);
                        if rc != ADL_OK {
                            errors.push(format!("FanControl_Set (rc={})", rc));
                        }
                    }
                }
            }

            if let Some(f_ext_set) = self.fn_settings_ext_set {
                let mut valid = [0 as c_int; ODN_COUNT as usize];
                let mut values = [0 as c_int; ODN_COUNT as usize];
                let mut any = false;

                if let Some(z) = prof.zero_rpm {
                    valid[ODN_EXT_FAN_ZERO_RPM] = 1;
                    values[ODN_EXT_FAN_ZERO_RPM] = if z { 1 } else { 0 };
                    any = true;
                }
                for fp in &prof.fan_curve {
                    if fp.level < 5 {
                        let t_idx = ODN_EXT_FAN_CURVE_TEMP_1 + fp.level * 2;
                        let s_idx = t_idx + 1;
                        valid[t_idx] = 1;
                        values[t_idx] = fp.temp_c;
                        valid[s_idx] = 1;
                        values[s_idx] = fp.speed_pct;
                        any = true;
                    }
                }

                if any {
                    let rc =
                        f_ext_set(self.ctx, idx, ODN_COUNT, valid.as_ptr(), values.as_ptr());
                    if rc != ADL_OK {
                        errors.push(format!("SettingsExt_Set (rc={})", rc));
                    }
                }
            } else if let (Some(f_z), Some(z)) = (self.fn_zero_rpm_set, prof.zero_rpm) {
                let rc = f_z(self.ctx, idx, if z { 1 } else { 0 });
                if rc != ADL_OK {
                    errors.push(format!("ZeroRPMFan_Set (rc={})", rc));
                }
            }

            if let (Some(f_get), Some(f_set)) = (self.fn_power_limit_get, self.fn_power_limit_set) {
                let mut pwr = AdlOdnPowerLimitSetting::default();
                let _ = f_get(self.ctx, idx, &mut pwr);
                pwr.i_mode = ODN_CONTROL_MANUAL;
                if let Some(tdp) = prof.power_target_pct {
                    pwr.i_tdp_limit = tdp;
                }
                if let Some(mt) = prof.max_operating_temp {
                    pwr.i_max_operating_temperature = mt;
                }
                let rc = f_set(self.ctx, idx, &mut pwr);
                if rc != ADL_OK {
                    errors.push(format!("PowerLimit_Set (rc={})", rc));
                }
            }
        }

        if errors.is_empty() {
            Ok("Profile applied to GPU successfully.".to_string())
        } else {
            Err(format!("Partial failure: {}", errors.join(", ")))
        }
    }

    pub fn reset_defaults(&self, gpu: &GpuDevice) -> Result<String, String> {
        let idx = gpu.adapter_index;
        let mut errors = Vec::new();

        unsafe {
            let max_levels = self.max_perf_levels(idx);

            if let (Some(f_get), Some(f_set)) =
                (self.fn_sys_clocks_x2_get, self.fn_sys_clocks_x2_set)
            {
                let mut buf: AdlOdnPerformanceLevelsX2Buf = zeroed();
                buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevelX2>()) as c_int;
                buf.i_number_of_performance_levels = max_levels as c_int;
                if f_get(self.ctx, idx, &mut buf) == ADL_OK {
                    buf.i_mode = ODN_CONTROL_DEFAULT;
                    if f_set(self.ctx, idx, &mut buf) != ADL_OK {
                        buf.i_mode = ODN_CONTROL_AUTO;
                        let rc = f_set(self.ctx, idx, &mut buf);
                        if rc != ADL_OK {
                            errors.push(format!("GPU Reset (rc={})", rc));
                        }
                    }
                }
            } else if let (Some(f_get), Some(f_set)) =
                (self.fn_sys_clocks_get, self.fn_sys_clocks_set)
            {
                let mut buf: AdlOdnPerformanceLevelsBuf = zeroed();
                buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevel>()) as c_int;
                buf.i_number_of_performance_levels = max_levels as c_int;
                if f_get(self.ctx, idx, &mut buf) == ADL_OK {
                    buf.i_mode = ODN_CONTROL_DEFAULT;
                    if f_set(self.ctx, idx, &mut buf) != ADL_OK {
                        buf.i_mode = ODN_CONTROL_AUTO;
                        let rc = f_set(self.ctx, idx, &mut buf);
                        if rc != ADL_OK {
                            errors.push(format!("GPU Reset (rc={})", rc));
                        }
                    }
                }
            }

            if let (Some(f_get), Some(f_set)) =
                (self.fn_mem_clocks_x2_get, self.fn_mem_clocks_x2_set)
            {
                let mut buf: AdlOdnPerformanceLevelsX2Buf = zeroed();
                buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevelX2>()) as c_int;
                buf.i_number_of_performance_levels = max_levels as c_int;
                if f_get(self.ctx, idx, &mut buf) == ADL_OK {
                    buf.i_mode = ODN_CONTROL_DEFAULT;
                    if f_set(self.ctx, idx, &mut buf) != ADL_OK {
                        buf.i_mode = ODN_CONTROL_AUTO;
                        let rc = f_set(self.ctx, idx, &mut buf);
                        if rc != ADL_OK {
                            errors.push(format!("Mem Reset (rc={})", rc));
                        }
                    }
                }
            } else if let (Some(f_get), Some(f_set)) =
                (self.fn_mem_clocks_get, self.fn_mem_clocks_set)
            {
                let mut buf: AdlOdnPerformanceLevelsBuf = zeroed();
                buf.i_size = (12 + max_levels * size_of::<AdlOdnPerformanceLevel>()) as c_int;
                buf.i_number_of_performance_levels = max_levels as c_int;
                if f_get(self.ctx, idx, &mut buf) == ADL_OK {
                    buf.i_mode = ODN_CONTROL_DEFAULT;
                    if f_set(self.ctx, idx, &mut buf) != ADL_OK {
                        buf.i_mode = ODN_CONTROL_AUTO;
                        let rc = f_set(self.ctx, idx, &mut buf);
                        if rc != ADL_OK {
                            errors.push(format!("Mem Reset (rc={})", rc));
                        }
                    }
                }
            }

            if let (Some(f_get), Some(f_set)) = (self.fn_mem_timing_get, self.fn_mem_timing_set) {
                let (mut support, mut current, mut default, mut num_lvls) = (0, 0, 0, 0);
                let mut lvl_list: *mut c_int = null_mut();
                if f_get(
                    self.ctx,
                    idx,
                    &mut support,
                    &mut current,
                    &mut default,
                    &mut num_lvls,
                    &mut lvl_list,
                ) == ADL_OK
                    && support != 0
                {
                    let rc = f_set(self.ctx, idx, default);
                    if rc != ADL_OK {
                        errors.push(format!("Timing Reset (rc={})", rc));
                    }
                }
                adl_free(lvl_list.cast());
            }

            if let (Some(f_get), Some(f_set)) = (self.fn_fan_get, self.fn_fan_set) {
                let mut fan = AdlOdnFanControl::default();
                if f_get(self.ctx, idx, &mut fan) == ADL_OK {
                    fan.i_mode = ODN_CONTROL_DEFAULT;
                    if f_set(self.ctx, idx, &mut fan) != ADL_OK {
                        fan.i_mode = ODN_CONTROL_AUTO;
                        let rc = f_set(self.ctx, idx, &mut fan);
                        if rc != ADL_OK {
                            errors.push(format!("Fan Reset (rc={})", rc));
                        }
                    }
                }
            }

            if let (Some(f_get), Some(f_set)) =
                (self.fn_settings_ext_get, self.fn_settings_ext_set)
            {
                let (mut ext_caps, mut num_features) = (0, ODN_COUNT);
                let mut init_list: *mut AdlOdnExtSingleInitSetting = null_mut();
                let mut cur_list: *mut c_int = null_mut();
                if f_get(
                    self.ctx,
                    idx,
                    &mut ext_caps,
                    &mut num_features,
                    &mut init_list,
                    &mut cur_list,
                ) == ADL_OK
                    && num_features > 0
                    && !init_list.is_null()
                {
                    let init = std::slice::from_raw_parts(init_list, num_features as usize);
                    let mut valid = [0 as c_int; ODN_COUNT as usize];
                    let mut values = [0 as c_int; ODN_COUNT as usize];
                    if init.len() > ODN_EXT_FAN_ZERO_RPM {
                        valid[ODN_EXT_FAN_ZERO_RPM] = 1;
                        values[ODN_EXT_FAN_ZERO_RPM] = init[ODN_EXT_FAN_ZERO_RPM].default_value;
                    }
                    for i in ODN_EXT_FAN_CURVE_TEMP_1..(ODN_EXT_FAN_CURVE_TEMP_1 + 10) {
                        if i < init.len() && i < ODN_COUNT as usize {
                            valid[i] = 1;
                            values[i] = init[i].default_value;
                        }
                    }
                    let rc =
                        f_set(self.ctx, idx, ODN_COUNT, valid.as_ptr(), values.as_ptr());
                    if rc != ADL_OK {
                        errors.push(format!("SettingsExt Reset (rc={})", rc));
                    }
                }
                adl_free(init_list.cast());
                adl_free(cur_list.cast());
            }

            if let (Some(f_get), Some(f_set)) = (self.fn_power_limit_get, self.fn_power_limit_set) {
                let mut pwr = AdlOdnPowerLimitSetting::default();
                if f_get(self.ctx, idx, &mut pwr) == ADL_OK {
                    pwr.i_mode = ODN_CONTROL_DEFAULT;
                    if f_set(self.ctx, idx, &mut pwr) != ADL_OK {
                        pwr.i_mode = ODN_CONTROL_AUTO;
                        let rc = f_set(self.ctx, idx, &mut pwr);
                        if rc != ADL_OK {
                            errors.push(format!("Power Reset (rc={})", rc));
                        }
                    }
                }
            }
        }

        if errors.is_empty() {
            Ok("Reset all GPU settings to driver defaults.".to_string())
        } else {
            Err(format!("Reset issues: {}", errors.join(", ")))
        }
    }
}