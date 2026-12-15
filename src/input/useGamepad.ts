import { useEffect, useRef, useState } from "react";
import { emptyHold, pickPad, samplePad, stepPad, type PadCommand } from "./gamepad";

export function useGamepad(onCommand: (command: PadCommand) => void): boolean {
  const handler = useRef(onCommand);
  handler.current = onCommand;
  const [connected, setConnected] = useState(false);

  useEffect(() => {
    let hold = emptyHold();
    let wasConnected = false;
    let frame = 0;

    const applyConnection = (next: boolean) => {
      if (next === wasConnected) return;
      wasConnected = next;
      setConnected(next);
      if (!next) hold = emptyHold();
    };

    const tick = (now: number) => {
      const pads = navigator.getGamepads ? navigator.getGamepads() : [];
      const pad = pickPad(pads);
      applyConnection(pad !== null);
      if (pad) {
        const stepped = stepPad(hold, samplePad(pad), now);
        hold = stepped.hold;
        for (const command of stepped.commands) {
          try {
            handler.current(command);
          } catch (error) {
            console.error(error);
          }
        }
      }
      frame = requestAnimationFrame(tick);
    };

    const refresh = () => {
      const pads = navigator.getGamepads ? navigator.getGamepads() : [];
      applyConnection(pickPad(pads) !== null);
    };

    window.addEventListener("gamepadconnected", refresh);
    window.addEventListener("gamepaddisconnected", refresh);
    frame = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener("gamepadconnected", refresh);
      window.removeEventListener("gamepaddisconnected", refresh);
    };
  }, []);

  return connected;
}
