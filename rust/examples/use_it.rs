// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
// Ten seconds of a loud tone: the power comes down to THRESHOLD.
use wbs_rms_limiter::M466R;
use serde_json::json;

fn main() {
    let mut limiter = M466R::new();
    limiter.set(json!({"thld_db": -10.0, "window_s": 1.0}).as_object().unwrap()).expect("a setting in its range");
    let mut left: Vec<f32> = (0..480000).map(|sample_index| 0.8 * (sample_index as f32 * 0.1309).sin()).collect();
    let mut right = left.clone();
    for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        limiter.process(48000, &mut [left_block, right_block]); // planar blocks, changed in place
    }
    println!("{}", limiter.meters());
}
