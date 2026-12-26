# Test: M466R RMS Limiter

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/RMS-Limiter.WBSps.ca`): `cargo test` in `rust/`, or
`cargo test -p wbs-rms-limiter` from a workspace that patches it in. Known answers:

- **long_loud_pink_noise_is_held_to_threshold**: the done-when of XTM.WBSps.ca#139: a minute of pink noise 12 dB over THRESHOLD; every 3 s of the output reads −10 ± 0.5 dB RMS at WINDOW 1, 2 and 5 s (0.3 s: ± 0.7, it follows the noise's own swings).
- **short_peaks_pass_to_the_peak_stage**: 5 ms bursts at 0 dBFS on a −20 dBFS programme leave untouched, for the zone's peak limiter.
- **release_brings_it_back_and_out_is_straight_through**: RELEASE, IN out.
- **settings_are_checked**: a bad set changes nothing.

The insert wrapper and its golden file (`tests/golden/M466R.json`): `cargo test -p wbs-inserts` in
Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs RMS-Limiter.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on the view, and
`/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM.

1. On an M466R pick a flow on the RECEIVER. Its output is `<source>.RmsLimited`.
2. Play loud programme: after about WINDOW the GR VU goes down and LIM lights; a power meter on the output reads THRESHOLD.
3. A drum hit passes (the GR barely moves): the peak limiter after it catches it.
4. In a venue (PLACEMENT ▸ LOUDSPEAKERS): each PA zone's RMS key and RMS THLD run the same DSP before LIM.
5. Click the yellow label: write a name, 8 letters.
