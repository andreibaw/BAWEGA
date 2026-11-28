use crate::adl::AdlSession;
use crate::models::{EditableProfile, GpuSnapshot, ParamBounds};
use crate::profiles::{verify_applied, ProfileStore};
use std::collections::VecDeque;

pub const MAX_HIST: usize = 160;
pub const INTERVAL_STEPS_MS: &[u64] = &[100, 250, 500, 1000, 2000];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FocusTarget {
    GpuClock(usize),
    GpuVolt(usize),
    GpuEnable(usize),
    MemClock(usize),
    MemVolt(usize),
    MemEnable(usize),
    TimingLevel,
    PowerTarget,
    MaxTemp,
    FanTemp(usize),
    FanSpeed(usize),
    ZeroRpm,
    AcousticLimit,
    TargetTemp,
    MinFan,
}

#[derive(Clone, Debug)]
pub enum PromptKind {
    NewProfile,
    RenameProfile(usize),
}

#[derive(Clone, Debug)]
pub struct TextPrompt {
    pub kind: PromptKind,
    pub title: String,
    pub input: String,
}

pub struct App {
    pub session: AdlSession,
    pub gpu_idx: usize,
    pub snapshot: GpuSnapshot,
    pub editor: EditableProfile,
    pub store: ProfileStore,
    pub active_profile_name: Option<String>,
    pub dropdown_open: bool,
    pub dropdown_idx: usize,
    pub confirm_delete_profile: bool,
    pub text_prompt: Option<TextPrompt>,
    pub panel: usize,
    pub row: usize,
    pub col: usize,
    pub typing_buf: Option<String>,
    pub confirm_reset: bool,
    pub status_msg: Option<(String, bool)>,
    pub paused: bool,
    pub interval_idx: usize,
    pub load_hist: VecDeque<u64>,
    pub power_hist: VecDeque<u64>,
    pub vram_hist: VecDeque<u64>,
}

impl App {
    pub fn new(session: AdlSession, store: ProfileStore, initial_err: Option<String>) -> Self {
        let snapshot = session.poll(&session.gpus[0]);
        let editor = snapshot.profile.clone();
        let active_profile_name = store
            .profiles
            .iter()
            .find(|p| verify_applied(&p.settings, &snapshot.profile).is_empty())
            .map(|p| p.name.clone());

        let mut app = Self {
            session,
            gpu_idx: 0,
            snapshot,
            editor,
            store,
            active_profile_name,
            dropdown_open: false,
            dropdown_idx: 0,
            confirm_delete_profile: false,
            text_prompt: None,
            panel: 0,
            row: 0,
            col: 0,
            typing_buf: None,
            confirm_reset: false,
            status_msg: initial_err.map(|e| (e, true)),
            paused: false,
            interval_idx: 2,
            load_hist: VecDeque::with_capacity(MAX_HIST),
            power_hist: VecDeque::with_capacity(MAX_HIST),
            vram_hist: VecDeque::with_capacity(MAX_HIST),
        };
        app.push_history();
        app.clamp_cursor();
        app
    }

    pub fn is_dirty(&self) -> bool {
        self.editor != self.snapshot.profile
    }

    pub fn preview_profile(&self) -> Option<&EditableProfile> {
        if self.dropdown_open {
            self.store.profiles.get(self.dropdown_idx).map(|p| &p.settings)
        } else {
            None
        }
    }

    pub fn displayed_profile(&self) -> &EditableProfile {
        self.preview_profile().unwrap_or(&self.editor)
    }

    pub fn refresh_telemetry(&mut self) {
        let was_clean = !self.is_dirty();
        let gpu = &self.session.gpus[self.gpu_idx];
        self.snapshot = self.session.poll(gpu);
        if was_clean {
            self.editor = self.snapshot.profile.clone();
        }
        self.push_history();
        self.clamp_cursor();
    }

    fn push_history(&mut self) {
        push_capped(
            &mut self.load_hist,
            self.snapshot.gpu_load_pct.clamp(0, 100) as u64,
        );
        let watts = self
            .snapshot
            .power_total_w
            .or(self.snapshot.power_chip_w)
            .unwrap_or(0.0)
            .max(0.0) as u64;
        push_capped(&mut self.power_hist, watts);

        let total_vram = self.session.gpus[self.gpu_idx].vram_total_mb;
        let vram_pct = match (self.snapshot.vram_used_mb, total_vram) {
            (Some(used), total) if total > 0 => ((used * 100) / total).clamp(0, 100) as u64,
            _ => 0,
        };
        push_capped(&mut self.vram_hist, vram_pct);
    }

    pub fn interval_ms(&self) -> u64 {
        INTERVAL_STEPS_MS[self.interval_idx]
    }

    pub fn slower(&mut self) {
        if self.interval_idx + 1 < INTERVAL_STEPS_MS.len() {
            self.interval_idx += 1;
        }
    }

    pub fn faster(&mut self) {
        if self.interval_idx > 0 {
            self.interval_idx -= 1;
        }
    }

    pub fn switch_gpu(&mut self) {
        if self.session.gpus.len() > 1 {
            self.gpu_idx = (self.gpu_idx + 1) % self.session.gpus.len();
            self.snapshot = self.session.poll(&self.session.gpus[self.gpu_idx]);
            self.editor = self.snapshot.profile.clone();
            self.load_hist.clear();
            self.power_hist.clear();
            self.vram_hist.clear();
            self.push_history();
            self.clamp_cursor();
        }
    }

    pub fn revert_edits(&mut self) {
        self.editor = self.snapshot.profile.clone();
        self.status_msg = Some(("Reverted unapplied edits.".into(), false));
    }

    pub fn toggle_dropdown(&mut self) {
        self.dropdown_open = !self.dropdown_open;
        self.confirm_delete_profile = false;
        if self.dropdown_open && !self.store.profiles.is_empty() {
            if let Some(ref name) = self.active_profile_name {
                if let Some(idx) = self.store.index_of(name) {
                    self.dropdown_idx = idx;
                }
            }
            self.dropdown_idx = self.dropdown_idx.min(self.store.profiles.len() - 1);
        }
    }

    pub fn dropdown_up(&mut self) {
        if !self.store.profiles.is_empty() {
            let len = self.store.profiles.len();
            self.dropdown_idx = if self.dropdown_idx == 0 {
                len - 1
            } else {
                self.dropdown_idx - 1
            };
        }
    }

    pub fn dropdown_down(&mut self) {
        if !self.store.profiles.is_empty() {
            self.dropdown_idx = (self.dropdown_idx + 1) % self.store.profiles.len();
        }
    }

    pub fn load_selected_profile(&mut self) {
        if let Some(prof) = self.store.profiles.get(self.dropdown_idx) {
            self.editor = prof.settings.clone();
            self.active_profile_name = Some(prof.name.clone());
            self.dropdown_open = false;
            self.status_msg = Some((
                format!("Loaded '{}' into editor. Press [A] to apply.", prof.name),
                false,
            ));
            self.clamp_cursor();
        }
    }

    pub fn apply_selected_profile(&mut self) {
        if let Some(prof) = self.store.profiles.get(self.dropdown_idx) {
            self.editor = prof.settings.clone();
            self.active_profile_name = Some(prof.name.clone());
            self.dropdown_open = false;
            self.apply();
        }
    }

    pub fn save_current_profile(&mut self) {
        let target_name = if self.dropdown_open {
            self.store
                .profiles
                .get(self.dropdown_idx)
                .map(|p| p.name.clone())
        } else {
            self.active_profile_name.clone()
        };

        if let Some(name) = target_name {
            let idx = self.store.upsert(name.clone(), self.editor.clone());
            match self.store.save() {
                Ok(()) => {
                    self.dropdown_idx = idx;
                    self.active_profile_name = Some(name.clone());
                    self.status_msg = Some((format!("Saved profile '{}'.", name), false));
                }
                Err(e) => self.status_msg = Some((e, true)),
            }
        } else {
            self.open_new_profile_prompt();
        }
    }

    pub fn open_new_profile_prompt(&mut self) {
        self.text_prompt = Some(TextPrompt {
            kind: PromptKind::NewProfile,
            title: "Save Current Settings as New Profile Name:".into(),
            input: String::new(),
        });
    }

    pub fn open_rename_prompt(&mut self) {
        if let Some(p) = self.store.profiles.get(self.dropdown_idx) {
            self.text_prompt = Some(TextPrompt {
                kind: PromptKind::RenameProfile(self.dropdown_idx),
                title: format!("Rename Profile '{}':", p.name),
                input: p.name.clone(),
            });
        }
    }

    pub fn delete_selected_profile(&mut self) {
        if self.dropdown_idx < self.store.profiles.len() {
            let removed = self.store.profiles.remove(self.dropdown_idx);
            if self.active_profile_name.as_deref() == Some(&removed.name) {
                self.active_profile_name = None;
            }
            if !self.store.profiles.is_empty() {
                self.dropdown_idx = self.dropdown_idx.min(self.store.profiles.len() - 1);
            } else {
                self.dropdown_idx = 0;
            }
            match self.store.save() {
                Ok(()) => {
                    self.status_msg = Some((format!("Deleted profile '{}'.", removed.name), false));
                }
                Err(e) => self.status_msg = Some((e, true)),
            }
        }
    }

    pub fn commit_text_prompt(&mut self) {
        let Some(prompt) = self.text_prompt.take() else {
            return;
        };
        let text = prompt.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        match prompt.kind {
            PromptKind::NewProfile => {
                let idx = self.store.upsert(text.clone(), self.editor.clone());
                match self.store.save() {
                    Ok(()) => {
                        self.dropdown_idx = idx;
                        self.active_profile_name = Some(text.clone());
                        self.status_msg = Some((format!("Created profile '{}'.", text), false));
                    }
                    Err(e) => self.status_msg = Some((e, true)),
                }
            }
            PromptKind::RenameProfile(idx) => {
                if let Some(p) = self.store.profiles.get_mut(idx) {
                    let old = p.name.clone();
                    p.name = text.clone();
                    if self.active_profile_name.as_deref() == Some(&old) {
                        self.active_profile_name = Some(text.clone());
                    }
                    match self.store.save() {
                        Ok(()) => {
                            self.status_msg =
                                Some((format!("Renamed '{}' -> '{}'.", old, text), false));
                        }
                        Err(e) => self.status_msg = Some((e, true)),
                    }
                }
            }
        }
    }

    fn panel_grid(&self, panel: usize) -> Vec<Vec<FocusTarget>> {
        match panel {
            0 => self
                .editor
                .gpu_pstates
                .iter()
                .enumerate()
                .filter(|(_, p)| p.controllable)
                .map(|(i, _)| {
                    vec![
                        FocusTarget::GpuClock(i),
                        FocusTarget::GpuVolt(i),
                        FocusTarget::GpuEnable(i),
                    ]
                })
                .collect(),
            1 => {
                let mut rows: Vec<Vec<FocusTarget>> = self
                    .editor
                    .mem_pstates
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.controllable)
                    .map(|(i, _)| {
                        vec![
                            FocusTarget::MemClock(i),
                            FocusTarget::MemVolt(i),
                            FocusTarget::MemEnable(i),
                        ]
                    })
                    .collect();
                if self.editor.timing_level.is_some() {
                    rows.push(vec![FocusTarget::TimingLevel]);
                }
                if self.editor.power_target_pct.is_some() {
                    rows.push(vec![FocusTarget::PowerTarget]);
                }
                if self.editor.max_operating_temp.is_some() {
                    rows.push(vec![FocusTarget::MaxTemp]);
                }
                rows
            }
            _ => {
                let mut rows: Vec<Vec<FocusTarget>> = self
                    .editor
                    .fan_curve
                    .iter()
                    .enumerate()
                    .map(|(i, _)| vec![FocusTarget::FanTemp(i), FocusTarget::FanSpeed(i)])
                    .collect();
                if self.editor.zero_rpm.is_some() {
                    rows.push(vec![FocusTarget::ZeroRpm]);
                }
                if self.editor.acoustic_limit_mhz.is_some() {
                    rows.push(vec![FocusTarget::AcousticLimit]);
                }
                if self.editor.fan_target_temp.is_some() {
                    rows.push(vec![FocusTarget::TargetTemp]);
                }
                if self.editor.fan_min_limit.is_some() {
                    rows.push(vec![FocusTarget::MinFan]);
                }
                rows
            }
        }
    }

    pub fn clamp_cursor(&mut self) {
        self.panel = self.panel.min(2);
        let grid = self.panel_grid(self.panel);
        if grid.is_empty() {
            for p in 0..3 {
                if !self.panel_grid(p).is_empty() {
                    self.panel = p;
                    break;
                }
            }
        }
        let grid = self.panel_grid(self.panel);
        if grid.is_empty() {
            self.row = 0;
            self.col = 0;
        } else {
            self.row = self.row.min(grid.len() - 1);
            self.col = self.col.min(grid[self.row].len() - 1);
        }
    }

    pub fn current_focus(&self) -> Option<FocusTarget> {
        let grid = self.panel_grid(self.panel);
        grid.get(self.row)?.get(self.col).copied()
    }

    pub fn move_up(&mut self) {
        let grid = self.panel_grid(self.panel);
        if !grid.is_empty() {
            self.row = if self.row == 0 {
                grid.len() - 1
            } else {
                self.row - 1
            };
            self.col = self.col.min(grid[self.row].len() - 1);
        }
    }

    pub fn move_down(&mut self) {
        let grid = self.panel_grid(self.panel);
        if !grid.is_empty() {
            self.row = (self.row + 1) % grid.len();
            self.col = self.col.min(grid[self.row].len() - 1);
        }
    }

    pub fn move_left(&mut self) {
        let grid = self.panel_grid(self.panel);
        if !grid.is_empty() && self.col > 0 {
            self.col -= 1;
            return;
        }
        for step in 1..=3 {
            let np = (self.panel + 3 - step) % 3;
            let ngrid = self.panel_grid(np);
            if !ngrid.is_empty() {
                self.panel = np;
                self.row = self.row.min(ngrid.len() - 1);
                self.col = ngrid[self.row].len() - 1;
                return;
            }
        }
    }

    pub fn move_right(&mut self) {
        let grid = self.panel_grid(self.panel);
        if !grid.is_empty() && self.col + 1 < grid[self.row].len() {
            self.col += 1;
            return;
        }
        for step in 1..=3 {
            let np = (self.panel + step) % 3;
            let ngrid = self.panel_grid(np);
            if !ngrid.is_empty() {
                self.panel = np;
                self.row = self.row.min(ngrid.len() - 1);
                self.col = 0;
                return;
            }
        }
    }

    pub fn target_info(&self, target: FocusTarget) -> (String, ParamBounds, i32, i32, bool) {
        let r = &self.snapshot.ranges;
        match target {
            FocusTarget::GpuClock(i) => (
                format!("GPU P{} Core (MHz)", self.editor.gpu_pstates[i].level),
                effective_bounds(&r.gpu_clock_mhz, 100, 2600),
                5,
                25,
                true,
            ),
            FocusTarget::GpuVolt(i) => (
                format!("GPU P{} Voltage (mV)", self.editor.gpu_pstates[i].level),
                effective_bounds(&r.vddc_mv, 650, 1300),
                5,
                25,
                true,
            ),
            FocusTarget::GpuEnable(i) => (
                format!("GPU P{} Enabled", self.editor.gpu_pstates[i].level),
                ParamBounds::default(),
                1,
                1,
                false,
            ),
            FocusTarget::MemClock(i) => (
                format!("Memory P{} Clock (MHz)", self.editor.mem_pstates[i].level),
                effective_bounds(&r.mem_clock_mhz, 100, 1500),
                5,
                25,
                true,
            ),
            FocusTarget::MemVolt(i) => (
                format!("Memory P{} Voltage (mV)", self.editor.mem_pstates[i].level),
                effective_bounds(&r.vddc_mv, 650, 1300),
                5,
                25,
                true,
            ),
            FocusTarget::MemEnable(i) => (
                format!("Memory P{} Enabled", self.editor.mem_pstates[i].level),
                ParamBounds::default(),
                1,
                1,
                false,
            ),
            FocusTarget::TimingLevel => (
                "Memory Timing Level".into(),
                ParamBounds::default(),
                1,
                1,
                false,
            ),
            FocusTarget::PowerTarget => (
                "Power Target (%)".into(),
                effective_bounds(&r.power_pct, -50, 100),
                1,
                5,
                true,
            ),
            FocusTarget::MaxTemp => (
                "Max Operating Temp (C)".into(),
                effective_bounds(&r.max_temp_c, 50, 105),
                1,
                5,
                true,
            ),
            FocusTarget::FanTemp(i) => (
                format!("Fan Curve P{} Temp (C)", self.editor.fan_curve[i].level),
                effective_bounds(&r.fan_temp_c, 0, 105),
                1,
                5,
                true,
            ),
            FocusTarget::FanSpeed(i) => (
                format!("Fan Curve P{} Speed (%)", self.editor.fan_curve[i].level),
                effective_bounds(&r.fan_speed_pct, 0, 100),
                1,
                5,
                true,
            ),
            FocusTarget::ZeroRpm => ("Zero RPM Mode".into(), ParamBounds::default(), 1, 1, false),
            FocusTarget::AcousticLimit => (
                "Acoustic Limit (MHz)".into(),
                effective_bounds(&r.acoustic_mhz, 0, 2400),
                1,
                10,
                true,
            ),
            FocusTarget::TargetTemp => (
                "Fan Target Temp (C)".into(),
                effective_bounds(&r.fan_temp_c, 30, 105),
                1,
                5,
                true,
            ),
            FocusTarget::MinFan => (
                "Min Fan Limit".into(),
                ParamBounds {
                    min: 0,
                    max: 4000,
                    step: 1,
                    default: 0,
                },
                25,
                100,
                true,
            ),
        }
    }

    pub fn adjust_current(&mut self, dir: i32, coarse: bool) {
        let Some(target) = self.current_focus() else {
            return;
        };
        let (_, bounds, fine, big, _) = self.target_info(target);
        let delta = dir * if coarse { big } else { fine };

        match target {
            FocusTarget::GpuClock(i) => {
                let v = (self.editor.gpu_pstates[i].clock_mhz + delta).clamp(bounds.min, bounds.max);
                self.editor.gpu_pstates[i].clock_mhz = v;
            }
            FocusTarget::GpuVolt(i) => {
                let v = (self.editor.gpu_pstates[i].mv + delta).clamp(bounds.min, bounds.max);
                self.editor.gpu_pstates[i].mv = v;
            }
            FocusTarget::GpuEnable(i) => {
                self.editor.gpu_pstates[i].enabled = !self.editor.gpu_pstates[i].enabled;
            }
            FocusTarget::MemClock(i) => {
                let v = (self.editor.mem_pstates[i].clock_mhz + delta).clamp(bounds.min, bounds.max);
                self.editor.mem_pstates[i].clock_mhz = v;
            }
            FocusTarget::MemVolt(i) => {
                let v = (self.editor.mem_pstates[i].mv + delta).clamp(bounds.min, bounds.max);
                self.editor.mem_pstates[i].mv = v;
            }
            FocusTarget::MemEnable(i) => {
                self.editor.mem_pstates[i].enabled = !self.editor.mem_pstates[i].enabled;
            }
            FocusTarget::TimingLevel => {
                if let Some(cur) = self.editor.timing_level {
                    let lvls = &self.snapshot.ranges.timing_levels;
                    if !lvls.is_empty() {
                        let pos = lvls.iter().position(|&x| x == cur).unwrap_or(0);
                        let next = if dir >= 0 {
                            (pos + 1) % lvls.len()
                        } else {
                            (pos + lvls.len() - 1) % lvls.len()
                        };
                        self.editor.timing_level = Some(lvls[next]);
                    } else {
                        self.editor.timing_level = Some((cur + dir).clamp(0, 2));
                    }
                }
            }
            FocusTarget::PowerTarget => {
                if let Some(cur) = self.editor.power_target_pct {
                    self.editor.power_target_pct = Some((cur + delta).clamp(bounds.min, bounds.max));
                }
            }
            FocusTarget::MaxTemp => {
                if let Some(cur) = self.editor.max_operating_temp {
                    self.editor.max_operating_temp =
                        Some((cur + delta).clamp(bounds.min, bounds.max));
                }
            }
            FocusTarget::FanTemp(i) => {
                let v = (self.editor.fan_curve[i].temp_c + delta).clamp(bounds.min, bounds.max);
                self.editor.fan_curve[i].temp_c = v;
            }
            FocusTarget::FanSpeed(i) => {
                let v = (self.editor.fan_curve[i].speed_pct + delta).clamp(bounds.min, bounds.max);
                self.editor.fan_curve[i].speed_pct = v;
            }
            FocusTarget::ZeroRpm => {
                if let Some(z) = self.editor.zero_rpm {
                    self.editor.zero_rpm = Some(!z);
                }
            }
            FocusTarget::AcousticLimit => {
                if let Some(cur) = self.editor.acoustic_limit_mhz {
                    self.editor.acoustic_limit_mhz =
                        Some((cur + delta).clamp(bounds.min, bounds.max));
                }
            }
            FocusTarget::TargetTemp => {
                if let Some(cur) = self.editor.fan_target_temp {
                    self.editor.fan_target_temp = Some((cur + delta).clamp(bounds.min, bounds.max));
                }
            }
            FocusTarget::MinFan => {
                if let Some(cur) = self.editor.fan_min_limit {
                    self.editor.fan_min_limit = Some((cur + delta).clamp(bounds.min, bounds.max));
                }
            }
        }
    }

    pub fn set_numeric_current(&mut self, val: i32) {
        let Some(target) = self.current_focus() else {
            return;
        };
        let (_, bounds, _, _, is_num) = self.target_info(target);
        if !is_num {
            return;
        }
        let clamped = val.clamp(bounds.min, bounds.max);
        match target {
            FocusTarget::GpuClock(i) => self.editor.gpu_pstates[i].clock_mhz = clamped,
            FocusTarget::GpuVolt(i) => self.editor.gpu_pstates[i].mv = clamped,
            FocusTarget::MemClock(i) => self.editor.mem_pstates[i].clock_mhz = clamped,
            FocusTarget::MemVolt(i) => self.editor.mem_pstates[i].mv = clamped,
            FocusTarget::PowerTarget => self.editor.power_target_pct = Some(clamped),
            FocusTarget::MaxTemp => self.editor.max_operating_temp = Some(clamped),
            FocusTarget::FanTemp(i) => self.editor.fan_curve[i].temp_c = clamped,
            FocusTarget::FanSpeed(i) => self.editor.fan_curve[i].speed_pct = clamped,
            FocusTarget::AcousticLimit => self.editor.acoustic_limit_mhz = Some(clamped),
            FocusTarget::TargetTemp => self.editor.fan_target_temp = Some(clamped),
            FocusTarget::MinFan => self.editor.fan_min_limit = Some(clamped),
            _ => {}
        }
    }

    pub fn apply(&mut self) {
        let gpu = &self.session.gpus[self.gpu_idx];
        let expected = self.editor.clone();
        match self.session.apply_profile(gpu, &expected) {
            Ok(_) => {
                std::thread::sleep(std::time::Duration::from_millis(80));
                self.snapshot = self.session.poll(gpu);
                let mismatches = verify_applied(&expected, &self.snapshot.profile);
                self.editor = self.snapshot.profile.clone();
                if mismatches.is_empty() {
                    self.status_msg = Some((
                        "Applied & verified all settings match driver readback.".to_string(),
                        false,
                    ));
                } else {
                    self.status_msg = Some((
                        format!("Applied, but driver adjusted: {}", mismatches.join("; ")),
                        true,
                    ));
                }
            }
            Err(err) => {
                self.status_msg = Some((err, true));
            }
        }
    }

    pub fn reset_defaults(&mut self) {
        let gpu = &self.session.gpus[self.gpu_idx];
        match self.session.reset_defaults(gpu) {
            Ok(msg) => {
                self.snapshot = self.session.poll(gpu);
                self.editor = self.snapshot.profile.clone();
                self.active_profile_name = None;
                self.status_msg = Some((msg, false));
            }
            Err(err) => {
                self.status_msg = Some((err, true));
            }
        }
    }
}

fn effective_bounds(b: &ParamBounds, fb_min: i32, fb_max: i32) -> ParamBounds {
    if b.max > b.min {
        b.clone()
    } else {
        ParamBounds {
            min: fb_min,
            max: fb_max,
            step: 1,
            default: 0,
        }
    }
}

fn push_capped(buf: &mut VecDeque<u64>, val: u64) {
    if buf.len() >= MAX_HIST {
        buf.pop_front();
    }
    buf.push_back(val);
}