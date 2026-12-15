import type { Emulator, Game } from "./api/launcher";

export type ConsoleSystem =
  | { kind: "all"; label: "Todos"; count: number }
  | { kind: "favorites"; label: "Favoritos"; count: number }
  | { kind: "unassigned"; label: "Sem plataforma"; count: number }
  | { kind: "platform"; label: string; count: number }
  | {
      kind: "emulator";
      label: string;
      count: number;
      emulatorId: string;
      profileId: string;
    };

export function systemKey(system: ConsoleSystem): string {
  if (system.kind === "emulator") return `emulator:${system.emulatorId}`;
  if (system.kind === "platform") return `platform:${system.label}`;
  return system.kind;
}

export function buildSystems(games: Game[], emulators: Emulator[]): ConsoleSystem[] {
  const platforms = new Map<string, number>();
  const emulatorCounts = new Map<string, number>();
  let unassigned = 0;
  let favorites = 0;
  for (const game of games) {
    if (game.favorite) favorites += 1;
    if (game.kind === "emulated" && game.emulatorId) {
      emulatorCounts.set(game.emulatorId, (emulatorCounts.get(game.emulatorId) ?? 0) + 1);
      continue;
    }
    const platform = game.platform.trim();
    if (!platform) unassigned += 1;
    else platforms.set(platform, (platforms.get(platform) ?? 0) + 1);
  }

  const emulatorSystems = emulators
    .slice()
    .sort((a, b) => a.name.localeCompare(b.name, "pt-BR"))
    .map(
      (emulator): ConsoleSystem => ({
        kind: "emulator",
        label: emulator.name,
        count: emulatorCounts.get(emulator.id) ?? 0,
        emulatorId: emulator.id,
        profileId: emulator.profileId,
      }),
    );

  const named = [...platforms.entries()]
    .sort((a, b) => a[0].localeCompare(b[0], "pt-BR"))
    .map(([label, count]): ConsoleSystem => ({ kind: "platform", label, count }));

  const systems: ConsoleSystem[] = [
    { kind: "all", label: "Todos", count: games.length },
    { kind: "favorites", label: "Favoritos", count: favorites },
    ...emulatorSystems,
    ...named,
  ];
  if (unassigned > 0) {
    systems.push({ kind: "unassigned", label: "Sem plataforma", count: unassigned });
  }
  return systems;
}

export function gamesForSystem(games: Game[], system: ConsoleSystem, query: string): Game[] {
  const needle = query.trim().toLowerCase();
  return games.filter((game) => {
    if (system.kind === "favorites" && !game.favorite) return false;
    if (system.kind === "emulator" && game.emulatorId !== system.emulatorId) return false;
    if (system.kind === "unassigned" && (game.platform.trim() || (game.kind === "emulated" && game.emulatorId))) {
      return false;
    }
    if (system.kind === "platform") {
      if (game.kind === "emulated" && game.emulatorId) return false;
      if (game.platform.trim() !== system.label) return false;
    }
    if (!needle) return true;
    return game.title.toLowerCase().includes(needle);
  });
}

export function playedLabel(game: Game): string {
  if (!game.lastPlayedAt || game.playCount === 0) return "Nunca jogado";
  const date = new Date(game.lastPlayedAt);
  const when = Number.isNaN(date.getTime())
    ? game.lastPlayedAt
    : new Intl.DateTimeFormat("pt-BR", { dateStyle: "medium", timeStyle: "short" }).format(date);
  const times = game.playCount === 1 ? "1 vez" : `${game.playCount} vezes`;
  return `${times} · ${when}`;
}
