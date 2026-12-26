// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M466R, the RMS (Root Mean Square) Limiter: protects a venue's loudspeakers from long loud passages. It holds the
//! power over a window of seconds (what heats a voice coil) to THRESHOLD, and lets short peaks pass on to the peak
//! stage (the zone's M466 limiter and hard ceiling, which catch them).
//!
//! The M466 Limiter Compressor family, R for RMS (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59,
//! item 3.2, XTM.WBSps.ca#139; user, 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo").
//! This repository's DSP, wrapped as an insert by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`, the insert
//! "M466R"); the venues' PA (Public Address) zones run it before their peak limiter (PLACE.STAGE.WBSps.ca
//! `rust/venues/src/limiter.rs`), and the face stands in the XTM (Ward-Beck XTM console) LEVEL rack.
//!
//! The signal:
//!
//! 1. The detector: the mean square of all channels (the power to the loudspeakers), one pole over WINDOW
//!    (0.1 … 10 seconds; the VU (Volume Unit) meter of the M467 is 300 milliseconds), in decibels: the RMS.
//! 2. The gain it wants: THRESHOLD (−40 … 0 dBFS (decibels relative to full scale) RMS) − RMS when over, 0 under (infinite
//!    ratio, feed-forward on the input's RMS, so the output's RMS sits on THRESHOLD).
//! 3. The gain goes down with ATTACK (half of WINDOW: faster, it would chase the noise's own slow swings and pull the
//!    mean under THRESHOLD) and back up with RELEASE
//!    (0.5 … 30 seconds), one pole in decibels, ramped sample by sample; the same on every channel.
//!
//! Why a slow RMS and not a peak limiter: the voice coil heats from the power over seconds. A peak limiter that held
//! a long loud passage would pump; this one only leans on the level when the power stays high.
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

/// THRESHOLD, dBFS RMS: lowest and highest. Why: `set` checks each control against its range, and the face draws them.
pub const THRESHOLD_DECIBELS: (f32, f32) = (-40.0, 0.0);
/// WINDOW, seconds: how long the power is averaged.
pub const WINDOW_SECONDS: (f32, f32) = (0.1, 10.0);
/// RELEASE, seconds: how fast the gain comes back.
pub const RELEASE_SECONDS: (f32, f32) = (0.5, 30.0);
/// How fast the gain-reduction meter falls back, decibels per second. Why: the face reads every 100 milliseconds.
const FALL_DECIBELS_PER_SECOND: f32 = 20.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(key: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{key} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn number(key: &str, value: &Value, (lowest, highest): (f32, f32)) -> Result<f32, String> {
    let setting = value.as_f64().ok_or_else(|| format!("{key} must be a number"))? as f32;
    if !(lowest..=highest).contains(&setting) {
        return Err(format!("{key} must be {lowest} … {highest}"));
    }
    Ok(setting)
}

/// The M466R: its controls, the power detector, the gain and the meters.
pub struct M466R {
    insert: bool,
    threshold_decibels: f32,
    window_seconds: f32,
    release_seconds: f32,
    /// the mean square (f64: a 10 second pole at 48 kilohertz is 1 − 2e-6)
    mean_square: f64,
    /// the gain in decibels (≤ 0)
    gain_decibels: f32,
    gain_reduction_meter: f32,
    rms_decibels: f32,
}

impl Default for M466R {
    fn default() -> M466R {
        M466R::new()
    }
}

impl M466R {
    /// In, THRESHOLD −10 dBFS RMS, WINDOW 1 second, RELEASE 3 seconds. Why: a programme at the console's nominal
    /// −20 dBFS is left alone; a long passage 10 decibels hotter is held there.
    pub fn new() -> M466R {
        M466R {
            insert: true,
            threshold_decibels: -10.0,
            window_seconds: 1.0,
            release_seconds: 3.0,
            mean_square: 0.0,
            gain_decibels: 0.0,
            gain_reduction_meter: 0.0,
            rms_decibels: -120.0,
        }
    }

    /// Limits `channels` (planar, in place). Why: the insert's process; no allocation.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        let frame_count = channels[0].len();
        let rate = sample_rate as f64;
        if !self.insert {
            self.gain_reduction_meter =
                (self.gain_reduction_meter - FALL_DECIBELS_PER_SECOND * frame_count as f32 / sample_rate as f32).max(0.0);
            return;
        }
        let window_pole = (-1.0 / (self.window_seconds as f64 * rate)).exp();
        let attack_pole = (-1.0 / (0.5 * self.window_seconds as f64 * rate)).exp() as f32;
        let release_pole = (-1.0 / (self.release_seconds as f64 * rate)).exp() as f32;
        let channel_share = 1.0 / channels.len() as f64;
        let mut deepest = 0.0f32;
        for frame_index in 0..frame_count {
            let power: f64 = channels
                .iter()
                .map(|channel| (channel[frame_index] as f64) * (channel[frame_index] as f64))
                .sum::<f64>()
                * channel_share;
            self.mean_square = window_pole * self.mean_square + (1.0 - window_pole) * power;
            let rms_decibels = if self.mean_square > 1e-20 { 10.0 * self.mean_square.log10() as f32 } else { -200.0 };
            let wanted = (self.threshold_decibels - rms_decibels).min(0.0);
            self.gain_decibels = if wanted < self.gain_decibels {
                attack_pole * self.gain_decibels + (1.0 - attack_pole) * wanted
            } else {
                release_pole * self.gain_decibels + (1.0 - release_pole) * wanted
            };
            let gain = 10f32.powf(self.gain_decibels / 20.0);
            for channel in channels.iter_mut() {
                channel[frame_index] *= gain;
            }
            deepest = deepest.max(-self.gain_decibels);
            self.rms_decibels = rms_decibels;
        }
        self.gain_reduction_meter =
            deepest.max(self.gain_reduction_meter - FALL_DECIBELS_PER_SECOND * frame_count as f32 / sample_rate as f32);
    }

    /// The settings, as the insert grammar has them (the keys are the wire names the faces read).
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "thld_db": self.threshold_decibels, "window_s": self.window_seconds, "release_s": self.release_seconds})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let (mut insert, mut threshold, mut window, mut release) =
            (self.insert, self.threshold_decibels, self.window_seconds, self.release_seconds);
        for (key, value) in changes {
            match key.as_str() {
                "insert" => insert = flag(key, value)?,
                "thld_db" => threshold = number(key, value, THRESHOLD_DECIBELS)?,
                "window_s" => window = number(key, value, WINDOW_SECONDS)?,
                "release_s" => release = number(key, value, RELEASE_SECONDS)?,
                _ => return Err(format!("M466R has no setting '{key}'")),
            }
        }
        (self.insert, self.threshold_decibels, self.window_seconds, self.release_seconds) = (insert, threshold, window, release);
        Ok(())
    }

    /// The gain reduction now (decibels, ≥ 0). Why: the venues' zone shows it beside the peak limiter's.
    pub fn gain_reduction_decibels(&self) -> f32 {
        -self.gain_decibels
    }

    /// Gives each meter of `meters` by name, as a number (a flag 0 or 1; no reading: NaN, not a number), without
    /// building JSON (JavaScript Object Notation).
    ///
    /// Why: a plugin reads the meters on its audio thread, which must not allocate (WBSps.ca-Site-building-tools#43).
    pub fn read_meters(&self, visit: &mut dyn FnMut(&'static str, f32)) {
        visit("gr_db", self.gain_reduction_meter);
        visit("rms_db", self.rms_decibels.max(-120.0));
        visit("lim", f32::from(u8::from(-self.gain_decibels >= 1.0)));
        visit("lamp", f32::from(u8::from(self.insert)));
    }

    /// The meters: `gr_db` (gain reduction, held, falling 20 decibels per second), `rms_db` (the detector), `lim`
    /// (1 decibel or more taken), `lamp` (IN).
    pub fn meters(&self) -> Value {
        json!({"gr_db": self.gain_reduction_meter, "rms_db": self.rms_decibels.max(-120.0), "lim": -self.gain_decibels >= 1.0, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pink noise (the generators' filter), `seconds` long, scaled to `rms_decibels` dBFS RMS. Why: the done-when's
    /// signal.
    fn pink(seconds: f32, rms_decibels: f32) -> Vec<f32> {
        let sample_count = (48000.0 * seconds) as usize;
        let mut seed = 0x2545f491u32;
        let mut filter_state = [0f64; 7];
        let mut out: Vec<f32> = (0..sample_count)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let white = seed as f64 / 4294967296.0 * 2.0 - 1.0;
                filter_state[0] = 0.99886 * filter_state[0] + white * 0.0555179;
                filter_state[1] = 0.99332 * filter_state[1] + white * 0.0750759;
                filter_state[2] = 0.969 * filter_state[2] + white * 0.153852;
                filter_state[3] = 0.8665 * filter_state[3] + white * 0.3104856;
                filter_state[4] = 0.55 * filter_state[4] + white * 0.5329522;
                filter_state[5] = -0.7616 * filter_state[5] - white * 0.016898;
                let pink_sample = filter_state.iter().sum::<f64>() + white * 0.5362;
                filter_state[6] = white * 0.115926;
                pink_sample as f32
            })
            .collect();
        let measured = rms(&out);
        let gain = 10f32.powf(rms_decibels / 20.0) / measured;
        out.iter_mut().for_each(|sample| *sample *= gain);
        out
    }

    fn rms(samples: &[f32]) -> f32 {
        ((samples.iter().map(|sample| (*sample as f64) * (*sample as f64)).sum::<f64>() / samples.len() as f64).sqrt()) as f32
    }

    fn decibels(amplitude: f32) -> f32 {
        20.0 * amplitude.log10()
    }

    fn run(limiter: &mut M466R, left: &mut [f32], right: &mut [f32]) {
        for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
            limiter.process(48000, &mut [left_block, right_block]);
        }
    }

    #[test]
    fn long_loud_pink_noise_is_held_to_threshold() {
        // The done-when of XTM.WBSps.ca#139: a minute of pink noise 12 decibels over THRESHOLD (−10 dBFS RMS),
        // stereo. Once settled, every 3 seconds of the output reads −10 ± 0.5 decibels RMS, at WINDOW 1 second (the
        // default), 2 seconds and 5 seconds. At 0.3 seconds the gain follows the noise's own swings more closely, so it
        // reads within 0.7 decibels (a little under).
        for (window, settle, tolerance) in [(1.0f32, 5usize, 0.5f32), (2.0, 10, 0.5), (5.0, 25, 0.5), (0.3, 3, 0.7)] {
            let mut limiter = M466R::new();
            limiter.set(json!({"thld_db": -10.0, "window_s": window}).as_object().unwrap()).unwrap();
            let mut left = pink(60.0, 2.0);
            let mut right = left.clone();
            run(&mut limiter, &mut left, &mut right);
            for second in (settle..58).step_by(3) {
                let got = decibels(rms(&left[second * 48000..(second + 3) * 48000]));
                assert!((got + 10.0).abs() <= tolerance, "WINDOW {window} s, from second {second}: {got:.2} dB RMS");
            }
            assert!(limiter.meters()["lim"] == json!(true));
        }
    }

    #[test]
    fn short_peaks_pass_to_the_peak_stage() {
        // Programme at −20 dBFS RMS with a 5 millisecond burst at 0 dBFS every second: the RMS stays under −10, the
        // bursts leave untouched (the zone's peak limiter is for them).
        let mut limiter = M466R::new();
        let mut left = pink(5.0, -20.0);
        for second in 1..5 {
            for burst_index in 0..240 {
                left[second * 48000 + burst_index] = if burst_index % 2 == 0 { 0.99 } else { -0.99 };
            }
        }
        let wanted = left.clone();
        let mut right = left.clone();
        run(&mut limiter, &mut left, &mut right);
        let worst = left.iter().zip(&wanted).map(|(got, expected)| (got - expected).abs()).fold(0.0f32, f32::max);
        assert!(worst < 1e-6, "untouched: {worst}");
        assert!(limiter.meters()["gr_db"].as_f64().unwrap() < 0.01);
    }

    #[test]
    fn release_brings_it_back_and_out_is_straight_through() {
        let mut limiter = M466R::new();
        let mut left = pink(10.0, 0.0);
        let mut right = left.clone();
        run(&mut limiter, &mut left, &mut right);
        assert!(limiter.gain_reduction_decibels() > 8.0, "taking about 10 dB: {}", limiter.gain_reduction_decibels());
        // quiet for 20 seconds: RELEASE 3 seconds brings the gain back
        let mut quiet_left = pink(20.0, -30.0);
        let mut quiet_right = quiet_left.clone();
        run(&mut limiter, &mut quiet_left, &mut quiet_right);
        assert!(limiter.gain_reduction_decibels() < 0.05, "{}", limiter.gain_reduction_decibels());
        limiter.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let mut loud_left = pink(1.0, 0.0);
        let original = loud_left.clone();
        let mut loud_right = loud_left.clone();
        run(&mut limiter, &mut loud_left, &mut loud_right);
        assert_eq!(loud_left, original);
    }

    #[test]
    fn settings_are_checked() {
        let mut limiter = M466R::new();
        assert!(limiter.set(json!({"window_s": 20.0}).as_object().unwrap()).is_err());
        assert!(limiter.set(json!({"thld_db": -20.0, "x": 1}).as_object().unwrap()).is_err());
        assert_eq!(limiter.settings()["thld_db"], json!(-10.0));
        limiter.set(json!({"release_s": 10.0}).as_object().unwrap()).unwrap();
        assert_eq!(limiter.settings()["release_s"], json!(10.0));
    }

    /// `read_meters` gives the same names and values as `meters`, before any audio and after a second of it.
    #[test]
    fn read_meters_gives_what_meters_gives() {
        let mut module = M466R::new();
        for round in 0..2 {
            if round == 1 {
                let mut left: Vec<f32> = (0..48_000).map(|sample_index| (sample_index as f32 * 0.13).sin() * 0.5).collect();
                let mut right = left.clone();
                for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
                    module.process(48_000, &mut [left_block, right_block]);
                }
            }
            let expected = module.meters();
            let mut count = 0;
            module.read_meters(&mut |name, value| {
                count += 1;
                let wanted = match &expected[name] {
                    serde_json::Value::Bool(flag) => f32::from(u8::from(*flag)),
                    serde_json::Value::Null => f32::NAN,
                    number => number.as_f64().expect("a meter is a number or a flag") as f32,
                };
                assert!(value == wanted || (value.is_nan() && wanted.is_nan()), "{name}: {value} is not {wanted}");
            });
            assert_eq!(Some(count), expected.as_object().map(|meters| meters.len()));
        }
    }
}
