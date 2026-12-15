export type PadCommand =
  | { kind: "move"; axis: "x" | "y"; direction: -1 | 1 }
  | { kind: "shoulder"; direction: -1 | 1 }
  | { kind: "confirm" }
  | { kind: "back" }
  | { kind: "menu" };

const DEADZONE = 0.5;
const REPEAT_DELAY = 380;
const REPEAT_EVERY = 140;

const BUTTON = {
  a: 0,
  b: 1,
  lb: 4,
  rb: 5,
  menu: 9,
  up: 12,
  down: 13,
  left: 14,
  right: 15,
} as const;

type Axis = -1 | 0 | 1;

export type PadSample = {
  x: Axis;
  y: Axis;
  a: boolean;
  b: boolean;
  menu: boolean;
  lb: boolean;
  rb: boolean;
};

export type PadHold = {
  x: Axis;
  y: Axis;
  nextX: number;
  nextY: number;
  a: boolean;
  b: boolean;
  menu: boolean;
  lb: boolean;
  rb: boolean;
};

export function emptyHold(): PadHold {
  return { x: 0, y: 0, nextX: 0, nextY: 0, a: false, b: false, menu: false, lb: false, rb: false };
}

export function isConsolePad(pad: Gamepad): boolean {
  if (!pad.connected) return false;
  if (pad.mapping === "standard") return true;
  return /xbox|xinput|045e/i.test(pad.id);
}

export function pickPad(pads: ArrayLike<Gamepad | null>): Gamepad | null {
  let fallback: Gamepad | null = null;
  for (let index = 0; index < pads.length; index += 1) {
    const pad = pads[index];
    if (!pad || !isConsolePad(pad)) continue;
    if (pad.mapping === "standard") return pad;
    fallback ??= pad;
  }
  return fallback;
}

export function samplePad(pad: Gamepad): PadSample {
  const down = (index: number) => {
    const button = pad.buttons[index];
    return Boolean(button && (button.pressed || button.value >= DEADZONE));
  };
  let x: Axis = 0;
  let y: Axis = 0;
  if (down(BUTTON.left)) x = -1;
  else if (down(BUTTON.right)) x = 1;
  if (down(BUTTON.up)) y = -1;
  else if (down(BUTTON.down)) y = 1;
  const axisX = pad.axes[0] ?? 0;
  const axisY = pad.axes[1] ?? 0;
  if (x === 0 && Math.abs(axisX) >= DEADZONE) x = axisX < 0 ? -1 : 1;
  if (y === 0 && Math.abs(axisY) >= DEADZONE) y = axisY < 0 ? -1 : 1;
  return {
    x,
    y,
    a: down(BUTTON.a),
    b: down(BUTTON.b),
    menu: down(BUTTON.menu),
    lb: down(BUTTON.lb),
    rb: down(BUTTON.rb),
  };
}

export function stepPad(previous: PadHold, sample: PadSample, now: number): { hold: PadHold; commands: PadCommand[] } {
  const commands: PadCommand[] = [];
  if (sample.a && !previous.a) commands.push({ kind: "confirm" });
  if (sample.b && !previous.b) commands.push({ kind: "back" });
  if (sample.menu && !previous.menu) commands.push({ kind: "menu" });
  if (sample.lb && !previous.lb) commands.push({ kind: "shoulder", direction: -1 });
  if (sample.rb && !previous.rb) commands.push({ kind: "shoulder", direction: 1 });

  const hold: PadHold = {
    ...previous,
    a: sample.a,
    b: sample.b,
    menu: sample.menu,
    lb: sample.lb,
    rb: sample.rb,
  };

  holdAxis(previous, hold, commands, "x", sample.x, now);
  holdAxis(previous, hold, commands, "y", sample.y, now);
  return { hold, commands };
}

function holdAxis(
  previous: PadHold,
  hold: PadHold,
  commands: PadCommand[],
  axis: "x" | "y",
  value: Axis,
  now: number,
) {
  const nextKey = axis === "x" ? "nextX" : "nextY";
  if (value === 0) {
    hold[axis] = 0;
    hold[nextKey] = 0;
    return;
  }
  if (previous[axis] !== value) {
    commands.push({ kind: "move", axis, direction: value });
    hold[axis] = value;
    hold[nextKey] = now + REPEAT_DELAY;
    return;
  }
  if (now >= previous[nextKey]) {
    commands.push({ kind: "move", axis, direction: value });
    hold[nextKey] = now + REPEAT_EVERY;
  }
}
