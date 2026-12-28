# Block diagrams: RMS-Limiter.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M466R RMS Limiter

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/m466r/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/m466r/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/m466r/pre_drive` |
| IN | switch | IN out: straight through | `racks/m466r/insert` |
| POWER SUM | mixer | Mean of the squares of all channels | – |
| RMS WINDOW | detector | One pole over WINDOW (0.1 to 10 s), in dBFS RMS | `racks/m466r/window_s` |
| GAIN COMPUTER | control | THRESHOLD (-40 to 0 dBFS RMS) - RMS when over, else 0 dB (infinite ratio, feed-forward) | `racks/m466r/thld_db` |
| ATTACK / RELEASE | control | One pole in dB: down with half of WINDOW, up with RELEASE (0.5 to 30 s) | `racks/m466r/release_s` |
| LIMITER GAIN | gain | Same gain on every channel | – |
| GAIN REDUCTION | meter | Deepest reduction, falls 20 dB/s; RMS level; LIM lamp at 1 dB or more | – |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/m466r/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/m466r/out_db` |
| OUTPUT | output | The flow after the insert | – |
