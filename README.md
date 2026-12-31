# M466R RMS Limiter

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M466R RMS Limiter

```mermaid
flowchart LR
    M466R__input(["INPUT"])
    M466R__chain_on{{"CHAIN ON"}}
    M466R__pre_gain[/"PRE GAIN"\]
    M466R__drive_in["DRIVE IN"]
    M466R__in_switch{{"IN"}}
    M466R__power(("POWER SUM"))
    M466R__window>"RMS WINDOW"]
    M466R__computer[["GAIN COMPUTER"]]
    M466R__smoothing[["ATTACK / RELEASE"]]
    M466R__gain[/"LIMITER GAIN"\]
    M466R__meter>"GAIN REDUCTION"]
    M466R__drive_out["DRIVE OUT"]
    M466R__trim_out[/"OUTPUT TRIM"\]
    M466R__output(["OUTPUT"])
    M466R__input --> M466R__chain_on
    M466R__chain_on --> M466R__pre_gain
    M466R__pre_gain --> M466R__drive_in
    M466R__drive_in --> M466R__in_switch
    M466R__in_switch --> M466R__gain
    M466R__in_switch --> M466R__power
    M466R__power --> M466R__window
    M466R__window -.-> M466R__computer
    M466R__window -.-> M466R__meter
    M466R__computer -.-> M466R__smoothing
    M466R__smoothing -.-> M466R__gain
    M466R__smoothing -.-> M466R__meter
    M466R__gain --> M466R__drive_out
    M466R__drive_out --> M466R__trim_out
    M466R__trim_out --> M466R__output
    M466R__chain_on --> M466R__output
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M466R RMS Limiter** | PROTECTS LOUDSPEAKERS FROM LONG LOUD SOUND | [#level-3](https://xtm.wbsps.ca/#level-3) | new; from [M466](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M466-Limiter-Compressor-Module) | [wbs-rms-limiter](https://github.com/WardBeckSystems/M466R-RMS-Limiter.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The M466R is a slow RMS (Root Mean Square) limiter. It protects loudspeakers from long loud passages.

- It holds the power over WINDOW to THRESHOLD.
- It lets short peaks go to the peak limiter.
- It runs in the Ward-Beck Audio Tap. Its face is in the Ward-Beck XTM (XTM console).

It is in the M466 Limiter Compressor family. R means RMS. The DSP (Digital Signal Processing) Modules Audit of
2026-12-13 (2026|59), item 3.2, asked for it ([XTM.WBSps.ca#139](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/139)).

- The XTM shows it in LEVEL bucket 3 (DYNAMICS ▸ LEVEL).
- Each venue PA (Public Address) zone runs it before its peak limiter (PLACE.STAGE.WBSps.ca).

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M466R RMS Limiter

#### What it is for

The M466R holds the average level of a sound. RMS (root mean square) is the average power, which is near to what heats a loudspeaker. Use it to protect loudspeakers or to hold a dense programme steady.

#### How it works

The Audio Tap runs the M466R as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .RmsLimited at the end; the source flow does not change. The module measures the average over WINDOW. When the average goes above THRESHOLD, it turns all channels down by the same amount. Short peaks pass, so a peak limiter must follow for those.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .RmsLimited, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Name strip** | The strip names the module. Click it to write 8 letters. |
| 3 | **Threshold screen** | Shows the threshold. |
| 4 | **THRESHOLD** | Sets the highest average level, from −40 to 0 dB. It starts at −10 dB. |
| 5 | **WINDOW s** | Sets the time over which the module measures the average, from 0.1 to 10 s. It starts at 1 s. |
| 6 | **RLS s** | Sets how slowly the level comes back, from 0.5 to 30 s. It starts at 3 s. |
| 7 | **VU meter** | Shows what the module takes away. The needle drops when it limits. |
| 8 | **LIM** | The red lamp lights when the module takes 1 dB or more away. |
| 9 | **IN lamp** | The red lamp lights while the module is in. |
| 10 | **RMS** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to protect a loudspeaker from too much power

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push RMS until the IN lamp lights.
3. Turn THRESHOLD to the average level that the loudspeaker can take.
4. Play the loudest programme.
5. Look that LIM lights and the needle drops.
6. Pick the .RmsLimited flow at the feed of the loudspeaker.

**Result:** The average level stays at THRESHOLD or below.

#### How to stop the short peaks as well

1. Go to an M466L.
2. Pick the .RmsLimited flow at its RECEIVER.
3. Push TRUE PEAK in.
4. Turn CEILING to the highest peak that you permit.

**Result:** The M466R holds the average, and the M466L holds the peaks.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| Short loud peaks still pass. | The module measures an average, not peaks. | Put an M466L after it with TRUE PEAK in. |
| The sound stays quiet after a loud part. | RLS s is long. | Turn RLS s down. |
| The controls move, but the sound does not change. | You listen to the source flow, or RMS is out. | Pick the .RmsLimited flow at the listener, and push RMS until its lamp lights. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M466R RMS Limiter" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LEVEL in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M466R for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#level-3](https://xtm.wbsps.ca/#level-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH RMS until its lamp lights.
5. TURN THRESHOLD to the level to hold.
6. TURN RLS for the return time.
7. WATCH LIM. It lights when it limits.
<!-- /made:use -->

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| THRESHOLD  | −40 … 0 dBFS RMS | the power it holds the output to (default −10) |
| WINDOW     | 0.1 … 10 s | the power's memory, as a voice coil's heat (default 1) |
| RELEASE    | 0.5 … 30 s | how fast the gain comes back (default 3) |

Meters: `gr_db` (the GR VU), `rms_db`, `lim` (1 dB or more), `lamp`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M466R | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M466R | out | `wbs-rack-m466r`, named `<source>.RmsLimited` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m466r/thld_db` is `GetRacksM466rThldDb` and `SetRacksM466rThldDb`; by OSC, the address `/racks/m466r/thld_db`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M466R.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M466R",
  "module": "M466R",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "thld_db": -10,
    "window_s": 1,
    "release_s": 3,
    "pre_gain_db": 0,
    "pre_drive": 0,
    "out_drive": 0,
    "out_db": 0
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M466R","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M466R","settings":{"thld_db":-10}}'
curl -s localhost:8467/api/racks -d '{"id":"M466R","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m466r/on` | M466R · IN | bool | true, false | – | – | get, set |
| `racks/m466r/insert` | M466R · INSERT | bool | true, false | – | – | get, set |
| `racks/m466r/thld_db` | M466R · THRESHOLD | number | −40 … 0 | dBFS | 0.5 | get, set |
| `racks/m466r/window_s` | M466R · WINDOW | number | 0.1 … 10 | s | 0.1 | get, set |
| `racks/m466r/release_s` | M466R · RELEASE | number | 0.5 … 30 | s | 0.5 | get, set |
| `racks/m466r/pre_gain_db` | M466R · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m466r/pre_drive` | M466R · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m466r/out_drive` | M466R · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m466r/out_db` | M466R · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-rms-limiter`](https://github.com/WardBeckSystems/M466R-RMS-Limiter.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const THRESHOLD_DECIBELS: (f32, f32) = (-40.0, 0.0)` | THRESHOLD, dBFS RMS: lowest and highest. |
| `const WINDOW_SECONDS: (f32, f32) = (0.1, 10.0)` | WINDOW, seconds: how long the power is averaged. |
| `const RELEASE_SECONDS: (f32, f32) = (0.5, 30.0)` | RELEASE, seconds: how fast the gain comes back. |
| `struct M466R` | The M466R: its controls, the power detector, the gain and the meters. |
| `fn new() -> M466R` (`M466R`) | In, THRESHOLD −10 dBFS RMS, WINDOW 1 second, RELEASE 3 seconds. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M466R`) | Limits `channels` (planar, in place). |
| `fn settings(&self) -> Value` (`M466R`) | The settings, as the insert grammar has them (the keys are the wire names the faces read). |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`M466R`) | Changes any of the settings, each checked; nothing changes if one is wrong. |
| `fn gain_reduction_decibels(&self) -> f32` (`M466R`) | The gain reduction now (decibels, ≥ 0). |
| `fn meters(&self) -> Value` (`M466R`) | The meters: `gr_db` (gain reduction, held, falling 20 decibels per second), `rms_db` (the detector), `lim` (1 decibel or more taken), `lamp` (IN). |

Insert id: `M466R`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `gr_db`, `rms_db`, `lim`, `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `m466r(id, labels, rackBreak)` | [web/M466R.ts](web/M466R.ts) | Makes an M466R face with id `id`; `labels` keeps the yellow labels (the LEVEL bucket's store). |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `thld_db`, `window_s`, `release_s`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-level-label`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-rms-limiter = { git = "https://github.com/WardBeckSystems/M466R-RMS-Limiter.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-rms-limiter` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M466R` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin**: `M466R` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `RMS-Limiter.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/level-view.ts`):

  ```ts
  import { m466r } from '../../RMS-Limiter.WBSps.ca/web/M466R';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs RMS-Limiter.WBSps.ca
```
<!-- /made:test -->

## On a job

Put it last but one before a loudspeaker: a peak limiter (M466L) comes after it. The M466R holds the average power;
the peak limiter catches the short peaks. Set THRESHOLD from the power that the loudspeaker can take for a long time.

## How it works

1. The detector: the mean square of all channels, one pole over WINDOW.
2. The gain it wants: THRESHOLD − RMS when over (infinite ratio, feed-forward on the input's power).
3. The gain goes down with half of WINDOW and back up with RELEASE, the same on every channel.

## MIDI 2.0

The draft profile is in [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json). `tools/midi2_profiles.py` writes these files. Do not edit them.

- The profile identifier is `7D 00 00 13 01` (bucket CONTROL, 19). `7D` is the development manufacturer identifier.
- The parameters of this module start with `racks/m466r/`.
- The profile also lists the parameters of the other inserts, because all inserts use the `racks` plugin.

## Install and deploy

- **Tap:** download a release of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). As an alternative, build it in its folder with `cargo build --release`.
- **Tap on Linux:** `linux/install.sh` installs the build as a user service. The Tap README gives the Windows and macOS steps.
- **DSP (Digital Signal Processing):** Ward-Beck-Plugin-Core takes this crate by its git URL. Build the Tap again to get a change.
- **Local build:** in a WBSps.ca checkout, `.cargo/config.toml` uses the clone in the Tap's `modules/RMS-Limiter.WBSps.ca/`.
- **Face:** this repository is a submodule of [XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca). Commit here first. Then update the submodule pointer in the XTM.
- **Check:** in the XTM folder, run `node tools/module-test.mjs RMS-Limiter.WBSps.ca`.
- **Publish (maintainer only):** in the XTM folder, run `tools/deploy-window.sh "<short description>"`. This command builds the site, uploads it, commits and pushes.

## Layout

- `rust/`: the DSP, crate `wbs-rms-limiter` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M466R`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M466R`, `M466R.2` …, output
  `<source>.RmsLimited`).
- `web/M466R.ts`: the face, for the XTM.
- [rust/examples/use_it.rs](rust/examples/use_it.rs): the module in your own Rust program.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
