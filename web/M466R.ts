/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M466R RMS Limiter (DSP Modules Audit 2026-12-13, 2026|59, item 3.2; XTM.WBSps.ca#139; was RML-1):
 * protects loudspeakers from long loud passages. It holds the power over WINDOW to THRESHOLD and lets short peaks pass
 * on to the peak limiter. The DSP is this repo's rust/ (wbs-rms-limiter), the insert "M466R" of Ward-Beck-Plugin-Core,
 * run by the Audio Tap (/api/racks; output `<source>.RmsLimited`) and in each venue PA zone before its peak limiter
 * (PLACE.STAGE.WBSps.ca, the zone's RMS knobs).
 *
 *   the yellow label    8 letters the user writes (click: the dot keyboard)
 *   -10.0 DB RMS        the red screen: THRESHOLD, exact
 *   THRESHOLD           −40 … 0 dBFS RMS, the big knob
 *   WINDOW · RELEASE    0.1 … 10 s (the power's memory, as a voice coil's heat) · 0.5 … 30 s
 *   GR                  the square VU on what it takes, the LIM lamp at 1 dB
 *   IN                  the red key: in / out
 *
 * Why a separate file: each module face has its own file. Used by: XTM src/views/level-view.ts (LEVEL rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import type { TapeStore } from '../../src/modules/masking-tape';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, mm; the left and right columns. Why: one module wide, as the M466P. */
const W = 55.49, C = W / 2, L = 15, R = 40.5;

/**
 * The knob caps, one colour per kind of parameter, the same on every new DSP face (user, 2026-12-13: "give the
 * parameters coloured knob caps"): time yellow, level / mix / threshold white, feedback red, rate / depth green,
 * frequency amber; ratio, range and pan stay black (shape, like Q on the equalisers).
 */
/** The M466R panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'label', at: [C, 186], w: 52 },
    { kind: 'html', key: 'thld', at: [C, 174], w: 52 },
    { kind: 'knob', key: 'thld_db', cap: 'white', label: 'THRESHOLD', at: [C, 149], d: 18, barrel: true, min: -40, max: 0, step: 0.5, unit: 'dBFS RMS', ticks: 9, scale: [[-40, '-40'], [-30, '-30'], [-20, '-20'], [-10, '-10'], [0, '0']] },
    { kind: 'text', at: [C, 129], s: 'THRESHOLD dB RMS', size: 2 },
    { kind: 'knob', key: 'window_s', cap: 'yellow', label: 'WINDOW', at: [L, 110], d: 12, min: 0.1, max: 10, log: true, step: 0.1, unit: 's', ticks: 5, scale: [[0.1, '.1'], [1, '1'], [10, '10']] },
    { kind: 'text', at: [L, 96], s: 'WINDOW s', size: 2 },
    { kind: 'knob', key: 'release_s', cap: 'yellow', label: 'RELEASE', at: [R, 110], d: 12, min: 0.5, max: 30, log: true, step: 0.1, unit: 's', ticks: 5, scale: [[0.5, '.5'], [3, '3'], [30, '30']] },
    { kind: 'text', at: [R, 96], s: 'RLS s', size: 2 },
    { kind: 'vu', at: [C, 64], w: 40, h: 28, meter: 'vu', square: true },
    { kind: 'led', label: 'LIM (taking 1 dB or more)', at: [L, 36], colour: 'red', meter: 'lim' },
    { kind: 'text', at: [L, 30], s: 'LIM', size: 2.2 },
    { kind: 'led', label: 'IN', at: [R, 40], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [R, 40], to: [R, 31] },
    { kind: 'push', key: 'insert', label: 'IN (lit: limiting)', at: [R, 31], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('RMS', [R, 31]),
  ],
};

/** Gives THRESHOLD as the screen shows it (-10.0 DB RMS). */
const thld = (v: number) => `${v < 0 ? '-' : ' '}${Math.abs(v).toFixed(1)} RMS`;

/**
 * Makes an M466R face with id `id`; `labels` keeps the yellow labels (the LEVEL rack's store). Why: the LEVEL rack
 * puts five in its third rack.
 */
export function m466r(id: string, labels: TapeStore, rackBreak = false): InsertFace {
  return {
    id, label: 'RMS LIMITER', groups: [], panel: PANEL, rackBreak,
    // GR on the VU as the M466M reads it: 0 VU = none, −20 = 20 dB taken
    meters: (live) => (live ? { ...live.meters, vu: -(+(live.meters.gr_db ?? 0)) } : {}),
    html: (s: Record<string, Setting>) => ({
      label: `<span class="rl-label" data-level-label="${id}" role="button" tabindex="0" title="Click: name it (8 letters)">${dotName(labels.text[id] || id, 8, 'rl-dm', 'yellow')}</span>`,
      thld: dotName(thld(+(s.thld_db ?? -10)), 9, 'rl-dm'),
    }),
  };
}
