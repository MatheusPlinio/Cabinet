import { emulatorArt } from "../assets/emulators";
import type { ConsoleSystem } from "../systems";

export function SystemFace({ system }: { system: ConsoleSystem }) {
  const art = system.kind === "emulator" ? emulatorArt(system.profileId) : null;
  if (!art) {
    return (
      <span className="system-plate">
        <span className="system-count">{countLabel(system.count)}</span>
        <strong>{system.label}</strong>
      </span>
    );
  }
  return (
    <span className="system-plate has-art">
      <img className="system-cover" src={art.cover} alt="" />
      <img className="system-icon" src={art.icon} alt="" />
      <span className="system-count">{countLabel(system.count)}</span>
      <strong>{system.label}</strong>
    </span>
  );
}

export function systemCover(system: ConsoleSystem): string | null {
  if (system.kind !== "emulator") return null;
  return emulatorArt(system.profileId)?.cover ?? null;
}

function countLabel(count: number): string {
  return count === 1 ? "1 jogo" : `${count} jogos`;
}
