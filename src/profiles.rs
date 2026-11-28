use crate::models::EditableProfile;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedProfile {
    pub name: String,
    pub settings: EditableProfile,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProfileStore {
    pub profiles: Vec<SavedProfile>,
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn store_path() -> PathBuf {
    exe_dir().join("profiles.json")
}

impl ProfileStore {
    pub fn load() -> Result<Self, String> {
        let path = store_path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
        if raw.trim().is_empty() {
            return Ok(Self::default());
        }
        serde_json::from_str(&raw)
            .map_err(|e| format!("Failed to parse {}: {}", path.display(), e))
    }

    pub fn save(&self) -> Result<(), String> {
        let path = store_path();
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize profiles: {}", e))?;
        fs::write(&path, json).map_err(|e| format!("Failed to write {}: {}", path.display(), e))
    }

    pub fn find(&self, name: &str) -> Option<&SavedProfile> {
        self.profiles
            .iter()
            .find(|p| p.name == name)
            .or_else(|| {
                self.profiles
                    .iter()
                    .find(|p| p.name.eq_ignore_ascii_case(name))
            })
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.profiles
            .iter()
            .position(|p| p.name == name)
            .or_else(|| {
                self.profiles
                    .iter()
                    .position(|p| p.name.eq_ignore_ascii_case(name))
            })
    }

    pub fn upsert(&mut self, name: String, settings: EditableProfile) -> usize {
        if let Some(idx) = self.index_of(&name) {
            self.profiles[idx].name = name;
            self.profiles[idx].settings = settings;
            idx
        } else {
            self.profiles.push(SavedProfile { name, settings });
            self.profiles.len() - 1
        }
    }
}

pub fn diff_summary(current: &EditableProfile, target: &EditableProfile) -> Vec<String> {
    let mut diffs = Vec::new();

    for tp in &target.gpu_pstates {
        if let Some(cp) = current.gpu_pstates.iter().find(|p| p.level == tp.level) {
            let mut parts = Vec::new();
            if cp.clock_mhz != tp.clock_mhz {
                parts.push(format!("{}→{} MHz", cp.clock_mhz, tp.clock_mhz));
            }
            if cp.mv != tp.mv {
                parts.push(format!("{}→{} mV", cp.mv, tp.mv));
            }
            if cp.enabled != tp.enabled {
                parts.push(format!(
                    "{}→{}",
                    if cp.enabled { "ON" } else { "OFF" },
                    if tp.enabled { "ON" } else { "OFF" }
                ));
            }
            if !parts.is_empty() {
                diffs.push(format!("GPU P{}: {}", tp.level, parts.join(", ")));
            }
        }
    }

    for tp in &target.mem_pstates {
        if let Some(cp) = current.mem_pstates.iter().find(|p| p.level == tp.level) {
            let mut parts = Vec::new();
            if cp.clock_mhz != tp.clock_mhz {
                parts.push(format!("{}→{} MHz", cp.clock_mhz, tp.clock_mhz));
            }
            if cp.mv != tp.mv {
                parts.push(format!("{}→{} mV", cp.mv, tp.mv));
            }
            if cp.enabled != tp.enabled {
                parts.push(format!(
                    "{}→{}",
                    if cp.enabled { "ON" } else { "OFF" },
                    if tp.enabled { "ON" } else { "OFF" }
                ));
            }
            if !parts.is_empty() {
                diffs.push(format!("Mem P{}: {}", tp.level, parts.join(", ")));
            }
        }
    }

    if let (Some(c), Some(t)) = (current.timing_level, target.timing_level) {
        if c != t {
            diffs.push(format!("Timing Level: {}→{}", c, t));
        }
    }
    if let (Some(c), Some(t)) = (current.power_target_pct, target.power_target_pct) {
        if c != t {
            diffs.push(format!("Power Target: {:+}%→{:+}%", c, t));
        }
    }
    if let (Some(c), Some(t)) = (current.max_operating_temp, target.max_operating_temp) {
        if c != t {
            diffs.push(format!("Max Temp: {}→{}°C", c, t));
        }
    }

    for tf in &target.fan_curve {
        if let Some(cf) = current.fan_curve.iter().find(|f| f.level == tf.level) {
            if cf.temp_c != tf.temp_c || cf.speed_pct != tf.speed_pct {
                diffs.push(format!(
                    "Fan P{}: {}°C/{}%→{}°C/{}%",
                    tf.level, cf.temp_c, cf.speed_pct, tf.temp_c, tf.speed_pct
                ));
            }
        }
    }

    if let (Some(c), Some(t)) = (current.zero_rpm, target.zero_rpm) {
        if c != t {
            diffs.push(format!(
                "Zero RPM: {}→{}",
                if c { "ON" } else { "OFF" },
                if t { "ON" } else { "OFF" }
            ));
        }
    }
    if let (Some(c), Some(t)) = (current.acoustic_limit_mhz, target.acoustic_limit_mhz) {
        if c != t {
            diffs.push(format!("Acoustic: {}→{} MHz", c, t));
        }
    }
    if let (Some(c), Some(t)) = (current.fan_target_temp, target.fan_target_temp) {
        if c != t {
            diffs.push(format!("Target Temp: {}→{}°C", c, t));
        }
    }
    if let (Some(c), Some(t)) = (current.fan_min_limit, target.fan_min_limit) {
        if c != t {
            diffs.push(format!("Min Fan: {}→{}", c, t));
        }
    }

    diffs
}

/// Strictly verifies every controllable setting read back from the driver against `expected`.
pub fn verify_applied(expected: &EditableProfile, actual: &EditableProfile) -> Vec<String> {
    let mut mismatches = Vec::new();

    for ep in &expected.gpu_pstates {
        match actual.gpu_pstates.iter().find(|p| p.level == ep.level) {
            None => mismatches.push(format!("GPU P{}: missing from driver readback", ep.level)),
            Some(ap) if ap.controllable => {
                if ap.clock_mhz != ep.clock_mhz {
                    mismatches.push(format!(
                        "GPU P{} Core: expected {} MHz, driver has {} MHz",
                        ep.level, ep.clock_mhz, ap.clock_mhz
                    ));
                }
                if ap.mv != ep.mv {
                    mismatches.push(format!(
                        "GPU P{} Volt: expected {} mV, driver has {} mV",
                        ep.level, ep.mv, ap.mv
                    ));
                }
                if ap.enabled != ep.enabled {
                    mismatches.push(format!(
                        "GPU P{} Enabled: expected {}, driver has {}",
                        ep.level, ep.enabled, ap.enabled
                    ));
                }
            }
            _ => {}
        }
    }

    for ep in &expected.mem_pstates {
        match actual.mem_pstates.iter().find(|p| p.level == ep.level) {
            None => mismatches.push(format!("Mem P{}: missing from driver readback", ep.level)),
            Some(ap) if ap.controllable => {
                if ap.clock_mhz != ep.clock_mhz {
                    mismatches.push(format!(
                        "Mem P{} Clock: expected {} MHz, driver has {} MHz",
                        ep.level, ep.clock_mhz, ap.clock_mhz
                    ));
                }
                if ap.mv != ep.mv {
                    mismatches.push(format!(
                        "Mem P{} Volt: expected {} mV, driver has {} mV",
                        ep.level, ep.mv, ap.mv
                    ));
                }
                if ap.enabled != ep.enabled {
                    mismatches.push(format!(
                        "Mem P{} Enabled: expected {}, driver has {}",
                        ep.level, ep.enabled, ap.enabled
                    ));
                }
            }
            _ => {}
        }
    }

    if let Some(exp) = expected.timing_level {
        if actual.timing_level != Some(exp) {
            mismatches.push(format!(
                "Timing Level: expected {}, driver has {:?}",
                exp, actual.timing_level
            ));
        }
    }
    if let Some(exp) = expected.power_target_pct {
        if actual.power_target_pct != Some(exp) {
            mismatches.push(format!(
                "Power Target: expected {}%, driver has {:?}%",
                exp, actual.power_target_pct
            ));
        }
    }
    if let Some(exp) = expected.max_operating_temp {
        if actual.max_operating_temp != Some(exp) {
            mismatches.push(format!(
                "Max Temp: expected {} C, driver has {:?} C",
                exp, actual.max_operating_temp
            ));
        }
    }

    for ef in &expected.fan_curve {
        match actual.fan_curve.iter().find(|f| f.level == ef.level) {
            None => mismatches.push(format!("Fan P{}: missing from driver readback", ef.level)),
            Some(af) => {
                if af.temp_c != ef.temp_c || af.speed_pct != ef.speed_pct {
                    mismatches.push(format!(
                        "Fan P{}: expected {}C/{}%, driver has {}C/{}%",
                        ef.level, ef.temp_c, ef.speed_pct, af.temp_c, af.speed_pct
                    ));
                }
            }
        }
    }

    if let Some(exp) = expected.zero_rpm {
        if actual.zero_rpm != Some(exp) {
            mismatches.push(format!(
                "Zero RPM: expected {}, driver has {:?}",
                exp, actual.zero_rpm
            ));
        }
    }
    if let Some(exp) = expected.acoustic_limit_mhz {
        if actual.acoustic_limit_mhz != Some(exp) {
            mismatches.push(format!(
                "Acoustic Limit: expected {} MHz, driver has {:?} MHz",
                exp, actual.acoustic_limit_mhz
            ));
        }
    }
    if let Some(exp) = expected.fan_target_temp {
        if actual.fan_target_temp != Some(exp) {
            mismatches.push(format!(
                "Target Temp: expected {} C, driver has {:?} C",
                exp, actual.fan_target_temp
            ));
        }
    }
    if let Some(exp) = expected.fan_min_limit {
        if actual.fan_min_limit != Some(exp) {
            mismatches.push(format!(
                "Min Fan Limit: expected {}, driver has {:?}",
                exp, actual.fan_min_limit
            ));
        }
    }

    mismatches
}