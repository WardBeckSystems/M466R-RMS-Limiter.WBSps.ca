// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M466R, the RMS Limiter: protects a venue's loudspeakers from long loud passages. It holds the power over a window
//! of seconds (what heats a voice coil) to THRESHOLD, and lets short peaks pass on to the peak stage (the zone's M466
//! limiter and hard ceiling, which catch them).
//!
//! The M466 Limiter Compressor family, R for RMS (DSP Modules Audit 2026-12-13, 2026|59, item 3.2, XTM.WBSps.ca#139;
//! user, 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo"). This repo's DSP, wrapped as an
//! insert by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`, the insert "M466R"); the venues' PA zones run it
//! before their peak limiter (PLACE.STAGE.WBSps.ca `rust/venues/src/limiter.rs`), and the face stands in the XTM's
//! LEVEL rack.
//!
//! The signal:
//!
//! 1. The detector: the mean square of all channels (the power to the loudspeakers), one pole over WINDOW
//!    (0.1 … 10 s; the M467's VU is 300 ms), in dB: the RMS.
//! 2. The gain it wants: THRESHOLD (−40 … 0 dBFS RMS) − RMS when over, 0 under (infinite ratio, feed-forward on the
//!    input's RMS, so the output's RMS sits on THRESHOLD).
//! 3. The gain goes down with ATTACK (half of WINDOW: faster, it would chase the noise's own slow swings and pull the
//!    mean under THRESHOLD) and back up with RELEASE
//!    (0.5 … 30 s), one pole in dB, ramped sample by sample; the same on every channel.
//!
//! Why a slow RMS and not a peak limiter: the voice coil heats from the power over seconds. A peak limiter that held
//! a long loud passage would pump; this one only leans on the level when the power stays high.
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

/// THRESHOLD, dBFS RMS: lowest and highest. Why: `set` checks each control against its range, and the face draws them.
pub const THLD_DB: (f32, f32) = (-40.0, 0.0);
/// WINDOW, s: how long the power is averaged.
pub const WINDOW_S: (f32, f32) = (0.1, 10.0);
/// RELEASE, s: how fast the gain comes back.
pub const RELEASE_S: (f32, f32) = (0.5, 30.0);
/// How fast the gain-reduction meter falls back, dB/s. Why: the face reads every 100 ms.
const FALL_DB_S: f32 = 20.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, (lo, hi): (f32, f32)) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} must be {lo} … {hi}"));
    }
    Ok(x)
}

/// The M466R: its controls, the power detector, the gain and the meters.
pub struct M466R {
    insert: bool,
    thld_db: f32,
    window_s: f32,
    release_s: f32,
    /// the mean square (f64: a 10 s pole at 48 kHz is 1 − 2e-6)
    ms: f64,
    /// the gain in dB (≤ 0)
    gain_db: f32,
    gr_meter: f32,
    rms_db: f32,
}

impl Default for M466R {
    fn default() -> M466R {
        M466R::new()
    }
}

impl M466R {
    /// In, THRESHOLD −10 dBFS RMS, WINDOW 1 s, RELEASE 3 s. Why: a programme at the console's nominal −20 dBFS is
    /// left alone; a long passage 10 dB hotter is held there.
    pub fn new() -> M466R {
        M466R { insert: true, thld_db: -10.0, window_s: 1.0, release_s: 3.0, ms: 0.0, gain_db: 0.0, gr_meter: 0.0, rms_db: -120.0 }
    }

    /// Limits `chans` (planar, in place). Why: the insert's process; no allocation.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || chans.is_empty() {
            return;
        }
        let n = chans[0].len();
        let fs = sample_rate as f64;
        if !self.insert {
            self.gr_meter = (self.gr_meter - FALL_DB_S * n as f32 / sample_rate as f32).max(0.0);
            return;
        }
        let kw = (-1.0 / (self.window_s as f64 * fs)).exp();
        let ka = (-1.0 / (0.5 * self.window_s as f64 * fs)).exp() as f32;
        let kr = (-1.0 / (self.release_s as f64 * fs)).exp() as f32;
        let inv = 1.0 / chans.len() as f64;
        let mut deepest = 0.0f32;
        for i in 0..n {
            let p: f64 = chans.iter().map(|c| (c[i] as f64) * (c[i] as f64)).sum::<f64>() * inv;
            self.ms = kw * self.ms + (1.0 - kw) * p;
            let rms_db = if self.ms > 1e-20 { 10.0 * self.ms.log10() as f32 } else { -200.0 };
            let want = (self.thld_db - rms_db).min(0.0);
            self.gain_db = if want < self.gain_db { ka * self.gain_db + (1.0 - ka) * want } else { kr * self.gain_db + (1.0 - kr) * want };
            let g = 10f32.powf(self.gain_db / 20.0);
            for c in chans.iter_mut() {
                c[i] *= g;
            }
            deepest = deepest.max(-self.gain_db);
            self.rms_db = rms_db;
        }
        self.gr_meter = deepest.max(self.gr_meter - FALL_DB_S * n as f32 / sample_rate as f32);
    }

    /// The settings, as the insert grammar has them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "thld_db": self.thld_db, "window_s": self.window_s, "release_s": self.release_s})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let (mut ins, mut t, mut w, mut r) = (self.insert, self.thld_db, self.window_s, self.release_s);
        for (k, v) in c {
            match k.as_str() {
                "insert" => ins = flag(k, v)?,
                "thld_db" => t = num(k, v, THLD_DB)?,
                "window_s" => w = num(k, v, WINDOW_S)?,
                "release_s" => r = num(k, v, RELEASE_S)?,
                _ => return Err(format!("M466R has no setting '{k}'")),
            }
        }
        (self.insert, self.thld_db, self.window_s, self.release_s) = (ins, t, w, r);
        Ok(())
    }

    /// The gain reduction now (dB, ≥ 0). Why: the venues' zone shows it beside the peak limiter's.
    pub fn gr_db(&self) -> f32 {
        -self.gain_db
    }

    /// The meters: `gr_db` (held, falling 20 dB/s), `rms_db` (the detector), `lim` (1 dB or more taken), `lamp` (IN).
    pub fn meters(&self) -> Value {
        json!({"gr_db": self.gr_meter, "rms_db": self.rms_db.max(-120.0), "lim": -self.gain_db >= 1.0, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pink noise (the generators' filter), `secs` long, scaled to `rms_db` dBFS RMS. Why: the done-when's signal.
    fn pink(secs: f32, rms_db: f32) -> Vec<f32> {
        let n = (48000.0 * secs) as usize;
        let mut seed = 0x2545f491u32;
        let mut b = [0f64; 7];
        let mut out: Vec<f32> = (0..n)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let w = seed as f64 / 4294967296.0 * 2.0 - 1.0;
                b[0] = 0.99886 * b[0] + w * 0.0555179;
                b[1] = 0.99332 * b[1] + w * 0.0750759;
                b[2] = 0.969 * b[2] + w * 0.153852;
                b[3] = 0.8665 * b[3] + w * 0.3104856;
                b[4] = 0.55 * b[4] + w * 0.5329522;
                b[5] = -0.7616 * b[5] - w * 0.016898;
                let v = b.iter().sum::<f64>() + w * 0.5362;
                b[6] = w * 0.115926;
                v as f32
            })
            .collect();
        let now = rms(&out);
        let g = 10f32.powf(rms_db / 20.0) / now;
        out.iter_mut().for_each(|x| *x *= g);
        out
    }

    fn rms(x: &[f32]) -> f32 {
        ((x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / x.len() as f64).sqrt()) as f32
    }

    fn db(x: f32) -> f32 {
        20.0 * x.log10()
    }

    fn run(m: &mut M466R, l: &mut [f32], r: &mut [f32]) {
        for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            m.process(48000, &mut [a, b]);
        }
    }

    #[test]
    fn long_loud_pink_noise_is_held_to_threshold() {
        // The done-when of XTM.WBSps.ca#139: a minute of pink noise 12 dB over THRESHOLD (−10 dBFS RMS), stereo. Once
        // settled, every 3 s of the output reads −10 ± 0.5 dB RMS, at WINDOW 1 s (the default), 2 s and 5 s. At 0.3 s
        // the gain follows the noise's own swings more closely, so it reads within 0.7 dB (a little under).
        for (window, settle, tol) in [(1.0f32, 5usize, 0.5f32), (2.0, 10, 0.5), (5.0, 25, 0.5), (0.3, 3, 0.7)] {
            let mut m = M466R::new();
            m.set(json!({"thld_db": -10.0, "window_s": window}).as_object().unwrap()).unwrap();
            let mut l = pink(60.0, 2.0);
            let mut r = l.clone();
            run(&mut m, &mut l, &mut r);
            for s in (settle..58).step_by(3) {
                let got = db(rms(&l[s * 48000..(s + 3) * 48000]));
                assert!((got + 10.0).abs() <= tol, "WINDOW {window} s, from second {s}: {got:.2} dB RMS");
            }
            assert!(m.meters()["lim"] == json!(true));
        }
    }

    #[test]
    fn short_peaks_pass_to_the_peak_stage() {
        // Programme at −20 dBFS RMS with a 5 ms burst at 0 dBFS every second: the RMS stays under −10, the bursts leave
        // untouched (the zone's peak limiter is for them).
        let mut m = M466R::new();
        let mut l = pink(5.0, -20.0);
        for s in 1..5 {
            for i in 0..240 {
                l[s * 48000 + i] = if i % 2 == 0 { 0.99 } else { -0.99 };
            }
        }
        let want = l.clone();
        let mut r = l.clone();
        run(&mut m, &mut l, &mut r);
        let worst = l.iter().zip(&want).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
        assert!(worst < 1e-6, "untouched: {worst}");
        assert!(m.meters()["gr_db"].as_f64().unwrap() < 0.01);
    }

    #[test]
    fn release_brings_it_back_and_out_is_straight_through() {
        let mut m = M466R::new();
        let mut l = pink(10.0, 0.0);
        let mut r = l.clone();
        run(&mut m, &mut l, &mut r);
        assert!(m.gr_db() > 8.0, "taking about 10 dB: {}", m.gr_db());
        // quiet for 20 s: RELEASE 3 s brings the gain back
        let mut q = pink(20.0, -30.0);
        let mut q2 = q.clone();
        run(&mut m, &mut q, &mut q2);
        assert!(m.gr_db() < 0.05, "{}", m.gr_db());
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let mut a = pink(1.0, 0.0);
        let b = a.clone();
        let mut c = a.clone();
        run(&mut m, &mut a, &mut c);
        assert_eq!(a, b);
    }

    #[test]
    fn settings_are_checked() {
        let mut m = M466R::new();
        assert!(m.set(json!({"window_s": 20.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"thld_db": -20.0, "x": 1}).as_object().unwrap()).is_err());
        assert_eq!(m.settings()["thld_db"], json!(-10.0));
        m.set(json!({"release_s": 10.0}).as_object().unwrap()).unwrap();
        assert_eq!(m.settings()["release_s"], json!(10.0));
    }
}
