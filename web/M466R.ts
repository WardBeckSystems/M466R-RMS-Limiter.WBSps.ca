/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M466R RMS (Root Mean Square) Limiter (DSP (Digital Signal Processing) Modules Audit 2026-12-13,
 * 2026|59, item 3.2; XTM.WBSps.ca#139; was RML-1): protects loudspeakers from long loud passages. It holds the power
 * over WINDOW to THRESHOLD and lets short peaks pass on to the peak limiter. The DSP is this repository's rust/
 * (wbs-rms-limiter), the insert "M466R" of Ward-Beck-Plugin-Core, run by the Audio Tap (/api/racks; output
 * `<source>.RmsLimited`) and in each venue PA (Public Address) zone before its peak limiter (PLACE.STAGE.WBSps.ca, the
 * zone's RMS knobs).
 *
 *   the yellow label    8 letters the user writes (click: the dot keyboard)
 *   -10.0 RMS           the red screen: THRESHOLD, exact
 *   THRESHOLD           −40 … 0 dBFS (decibels relative to full scale) RMS, the big knob
 *   WINDOW · RELEASE    0.1 … 10 seconds (the power's memory, as a voice coil's heat) · 0.5 … 30 seconds
 *   gain reduction      the square VU (Volume Unit) meter on what it takes, the limit lamp at 1 decibel
 *   IN                  the red key: in / out
 *
 * Why a separate file: each module face has its own file. Used by: XTM (Ward-Beck XTM console)
 * src/views/level-view.ts (LEVEL rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import type { TapeStore } from '../../src/modules/masking-tape';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, millimetres; the left and right columns. Why: one module wide, as the M466P. */
const PANEL_WIDTH = 55.49, CENTRE = PANEL_WIDTH / 2, LEFT_COLUMN = 15, RIGHT_COLUMN = 40.5;

/**
 * The knob caps, one colour per kind of parameter, the same on every new DSP face (user, 2026-12-13: "give the
 * parameters coloured knob caps"): time yellow, level / mix / threshold white, feedback red, rate / depth green,
 * frequency amber; ratio, range and pan stay black (shape, like Q on the equalisers).
 */
/** The M466R panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'label', at: [CENTRE, 186], width: 52 },
    { kind: 'html', key: 'thld', at: [CENTRE, 174], width: 52 },
    { kind: 'knob', key: 'thld_db', cap: 'white', label: 'THRESHOLD', at: [CENTRE, 149], diameter: 18, barrel: true, minimum: -40, maximum: 0, step: 0.5, unit: 'dBFS RMS', ticks: 9, scale: [[-40, '-40'], [-30, '-30'], [-20, '-20'], [-10, '-10'], [0, '0']] },
    { kind: 'text', at: [CENTRE, 129], text: 'THRESHOLD dB RMS', size: 2 },
    { kind: 'knob', key: 'window_s', cap: 'yellow', label: 'WINDOW', at: [LEFT_COLUMN, 110], diameter: 12, minimum: 0.1, maximum: 10, log: true, step: 0.1, unit: 's', ticks: 5, scale: [[0.1, '.1'], [1, '1'], [10, '10']] },
    { kind: 'text', at: [LEFT_COLUMN, 96], text: 'WINDOW s', size: 2 },
    { kind: 'knob', key: 'release_s', cap: 'yellow', label: 'RELEASE', at: [RIGHT_COLUMN, 110], diameter: 12, minimum: 0.5, maximum: 30, log: true, step: 0.1, unit: 's', ticks: 5, scale: [[0.5, '.5'], [3, '3'], [30, '30']] },
    { kind: 'text', at: [RIGHT_COLUMN, 96], text: 'RLS s', size: 2 },
    { kind: 'vu', at: [CENTRE, 64], width: 40, height: 28, meter: 'vu', square: true },
    { kind: 'led', label: 'LIM (taking 1 dB or more)', at: [LEFT_COLUMN, 36], colour: 'red', meter: 'lim' },
    { kind: 'text', at: [LEFT_COLUMN, 30], text: 'LIM', size: 2.2 },
    { kind: 'led', label: 'IN', at: [RIGHT_COLUMN, 40], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [RIGHT_COLUMN, 40], to: [RIGHT_COLUMN, 31] },
    { kind: 'push', key: 'insert', label: 'IN (lit: limiting)', at: [RIGHT_COLUMN, 31], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the equaliser and insert keys of the M466)
    keyName('RMS', [RIGHT_COLUMN, 31]),
  ],
};

/** Gives THRESHOLD as the screen shows it (-10.0 RMS). */
const thresholdScreen = (thresholdDecibels: number) => `${thresholdDecibels < 0 ? '-' : ' '}${Math.abs(thresholdDecibels).toFixed(1)} RMS`;

/**
 * Makes an M466R face with id `id`; `labels` keeps the yellow labels (the LEVEL rack's store). Why: the LEVEL rack
 * puts five in its third rack.
 */
export function m466r(id: string, labels: TapeStore, rackBreak = false): InsertFace {
  return {
    id, signalType: 'dynamics', label: 'RMS LIMITER', groups: [], panel: PANEL, rackBreak,
    // the gain reduction on the VU meter as the M466M reads it: 0 VU = none, −20 = 20 decibels taken
    meters: (live) => (live ? { ...live.meters, vu: -(+(live.meters.gr_db ?? 0)) } : {}),
    html: (settings: Record<string, Setting>) => ({
      label: `<span class="rl-label" data-level-label="${id}" role="button" tabindex="0" title="Click: name it (8 letters)">${dotName(labels.text[id] || id, 8, 'rl-dm', 'yellow')}</span>`,
      thld: dotName(thresholdScreen(+(settings.thld_db ?? -10)), 9, 'rl-dm'),
    }),
  };
}
