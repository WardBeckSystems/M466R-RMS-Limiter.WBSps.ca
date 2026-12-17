# M466R RMS Limiter

A slow RMS (thermal) limiter for the Ward-Beck XTM and the Ward-Beck Audio Tap: it protects loudspeakers from long loud passages. It holds the power over WINDOW to THRESHOLD and lets short peaks pass on to the peak limiter.

The M466 Limiter Compressor family, R for RMS. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.2
([XTM.WBSps.ca#139](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/139)); it stands in the XTM's LEVEL bucket 3 (PROCESSING ▸ LEVEL), and in every venue PA zone before its peak limiter (PLACE.STAGE.WBSps.ca).

## On a job

Put it last but one before a loudspeaker: a peak limiter (M466L) comes after it. The M466R holds the average power;
the peak limiter catches the short peaks. Set THRESHOLD from the power that the loudspeaker can take for a long time.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| THRESHOLD  | −40 … 0 dBFS RMS | the power it holds the output to (default −10) |
| WINDOW     | 0.1 … 10 s | the power's memory, as a voice coil's heat (default 1) |
| RELEASE    | 0.5 … 30 s | how fast the gain comes back (default 3) |

Meters: `gr_db` (the GR VU), `rms_db`, `lim` (1 dB or more), `lamp`.

## How it works

1. The detector: the mean square of all channels, one pole over WINDOW.
2. The gain it wants: THRESHOLD − RMS when over (infinite ratio, feed-forward on the input's power).
3. The gain goes down with half of WINDOW and back up with RELEASE, the same on every channel.

## Layout

- `rust/`: the DSP, crate `wbs-rms-limiter` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M466R`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M466R`, `M466R.2` …, output
  `<source>.RmsLimited`).
- `web/M466R.ts`: the face, for the XTM.
- [rust/examples/use_it.rs](rust/examples/use_it.rs): the module in your own Rust program.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
