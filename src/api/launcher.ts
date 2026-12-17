import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Update } from "@tauri-apps/plugin-updater";

export type GameKind = "native" | "emulated";

export type Game = {
  id: string;
  title: string;
  platform: string;
  kind: GameKind;
  exePath: string | null;
  romPath: string | null;
  emulatorId: string | null;
  arguments: string | null;
  workingDir: string | null;
  coverPath: string | null;
  favorite: boolean;
  lastPlayedAt: string | null;
  playCount: number;
  createdAt: string;
};

export type GameInput = {
  title: string;
  platform: string;
  kind: GameKind;
  exePath: string | null;
  romPath: string | null;
  emulatorId: string | null;
  arguments: string | null;
  workingDir: string | null;
  coverSource: string | null;
  favorite: boolean;
};

export type EmulatorOptions = {
  fullscreen: boolean;
  vsync: boolean;
  scale: number | null;
  renderer: string | null;
  core: string | null;
  useController: boolean;
  aspect: string | null;
  textureFilter: string | null;
  volume: number | null;
  audioBackend: string | null;
  audioRate: number | null;
  audioBuffer: number | null;
  biosPath: string | null;
  crop: string | null;
  displayScale: string | null;
  dithering: string | null;
  pgxp: boolean | null;
  anisotropic: string | null;
  deinterlace: string | null;
  audioSync: string | null;
  integerScale: boolean | null;
  interpolation: string | null;
  mute: boolean | null;
};

export type Emulator = {
  id: string;
  name: string;
  exePath: string;
  argumentsTemplate: string;
  workingDir: string | null;
  platform: string;
  profileId: string;
  options: EmulatorOptions;
  createdAt: string;
};

export type EmulatorInput = {
  name: string;
  exePath: string;
  argumentsTemplate: string;
  workingDir: string | null;
  platform: string;
  profileId: string;
  options: EmulatorOptions;
};

export type RendererChoice = {
  id: string;
  label: string;
};

export type EmulatorProfile = {
  id: string;
  name: string;
  platform: string;
  template: string;
  fullscreen: boolean;
  vsync: boolean;
  scale: boolean;
  renderers: RendererChoice[];
  core: boolean;
  controller: "builtin" | "dolphin" | "retroarch";
  controllerNote: string;
  scales: number[];
  aspects: RendererChoice[];
  filters: RendererChoice[];
  audioBackends: RendererChoice[];
  audioRates: number[];
  audioBuffers: number[];
  volume: boolean;
  bios: boolean;
  crops: RendererChoice[];
  displayScales: RendererChoice[];
  dithering: RendererChoice[];
  pgxp: boolean;
  anisotropic: RendererChoice[];
  deinterlace: RendererChoice[];
  audioSync: RendererChoice[];
  integerScale: boolean;
  interpolation: RendererChoice[];
  mute: boolean;
};

export type CatalogEmulator = {
  id: string;
  name: string;
  platform: string;
  emulatorId: string | null;
  ready: boolean;
};

export type InstallProgress = {
  profileId: string;
  phase: string;
  received: number;
  total: number | null;
};

export type PickKind = "executable" | "rom" | "image" | "directory" | "core" | "bios";

export function defaultEmulatorOptions(): EmulatorOptions {
  return {
    fullscreen: false,
    vsync: true,
    scale: null,
    renderer: null,
    core: null,
    useController: true,
    aspect: null,
    textureFilter: null,
    volume: null,
    audioBackend: null,
    audioRate: null,
    audioBuffer: null,
    biosPath: null,
    crop: null,
    displayScale: null,
    dithering: null,
    pgxp: null,
    anisotropic: null,
    deinterlace: null,
    audioSync: null,
    integerScale: null,
    interpolation: null,
    mute: null,
  };
}

export function listGames(): Promise<Game[]> {
  return invoke("list_games");
}

export function createGame(input: GameInput): Promise<Game> {
  return invoke("create_game", { input });
}

export type ImportRomsResult = {
  added: number;
  skipped: number;
};

export function importRoms(emulatorId: string, folder: string): Promise<ImportRomsResult> {
  return invoke("import_roms", { emulatorId, folder });
}

export function updateGame(id: string, input: GameInput): Promise<Game> {
  return invoke("update_game", { id, input });
}

export function deleteGame(id: string): Promise<void> {
  return invoke("delete_game", { id });
}

export function listEmulatorProfiles(): Promise<EmulatorProfile[]> {
  return invoke("list_emulator_profiles");
}

export function listEmulators(): Promise<Emulator[]> {
  return invoke("list_emulators");
}

export function createEmulator(input: EmulatorInput): Promise<Emulator> {
  return invoke("create_emulator", { input });
}

export function updateEmulator(id: string, input: EmulatorInput): Promise<Emulator> {
  return invoke("update_emulator", { id, input });
}

export function deleteEmulator(id: string): Promise<void> {
  return invoke("delete_emulator", { id });
}

export function listEmulatorCatalog(): Promise<CatalogEmulator[]> {
  return invoke("list_emulator_catalog");
}

export function installCatalogEmulator(profileId: string): Promise<Emulator> {
  return invoke("install_catalog_emulator", { profileId });
}

export async function onInstallProgress(handler: (progress: InstallProgress) => void): Promise<() => void> {
  const host = window as Window & { __TAURI_INTERNALS__?: unknown };
  if (!host.__TAURI_INTERNALS__) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<InstallProgress>("emulator-install", (event) => handler(event.payload));
}

export type CoverFetchResult = {
  found: number;
  missing: number;
  skipped: number;
};

export type CoverProgress = {
  emulatorId: string;
  done: number;
  total: number;
};

export async function onCoverProgress(handler: (progress: CoverProgress) => void): Promise<() => void> {
  const host = window as Window & { __TAURI_INTERNALS__?: unknown };
  if (!host.__TAURI_INTERNALS__) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<CoverProgress>("cover-fetch", (event) => handler(event.payload));
}

export async function fetchCovers(
  emulatorId: string,
  onProgress: (progress: CoverProgress) => void,
): Promise<CoverFetchResult> {
  const stop = await onCoverProgress(onProgress);
  try {
    return await invoke("fetch_covers", { emulatorId });
  } finally {
    stop();
  }
}

export function pickPath(kind: PickKind): Promise<string | null> {
  return invoke("pick_path", { kind });
}

export function launchGame(id: string): Promise<void> {
  return invoke("launch_game", { id });
}

export function launchEmulator(id: string): Promise<void> {
  return invoke("launch_emulator", { id });
}

export async function toggleFullscreen(): Promise<void> {
  const host = window as Window & { __TAURI_INTERNALS__?: unknown };
  if (!host.__TAURI_INTERNALS__) return;
  const current = getCurrentWindow();
  await current.setFullscreen(!(await current.isFullscreen()));
}

export function coverUrl(path: string | null): string | null {
  if (!path) return null;
  return convertFileSrc(path);
}

export function gameToInput(game: Game): GameInput {
  return {
    title: game.title,
    platform: game.platform,
    kind: game.kind,
    exePath: game.exePath,
    romPath: game.romPath,
    emulatorId: game.emulatorId,
    arguments: game.arguments,
    workingDir: game.workingDir,
    coverSource: game.coverPath,
    favorite: game.favorite,
  };
}

export type AppUpdate = {
  version: string;
  notes: string | null;
};

export type UpdateProgress =
  | { phase: "download"; percent: number | null }
  | { phase: "install" };

let pendingUpdate: Update | null = null;
let checkFlight: Promise<AppUpdate | null> | null = null;

function inTauri(): boolean {
  const host = window as Window & { __TAURI_INTERNALS__?: unknown };
  return Boolean(host.__TAURI_INTERNALS__);
}

export function checkAppUpdate(): Promise<AppUpdate | null> {
  if (!inTauri()) return Promise.resolve(null);
  if (checkFlight) return checkFlight;
  checkFlight = loadAppUpdate().finally(() => {
    checkFlight = null;
  });
  return checkFlight;
}

async function loadAppUpdate(): Promise<AppUpdate | null> {
  if (pendingUpdate) {
    await pendingUpdate.close();
    pendingUpdate = null;
  }
  try {
    const { check } = await import("@tauri-apps/plugin-updater");
    const update = await check();
    if (!update) return null;
    pendingUpdate = update;
    const notes = update.body?.trim();
    return { version: update.version, notes: notes ? notes : null };
  } catch {
    throw new Error("Não foi possível buscar a atualização.");
  }
}

export async function dismissAppUpdate(): Promise<void> {
  const current = pendingUpdate;
  pendingUpdate = null;
  if (current) await current.close();
}

export async function installAppUpdate(onProgress: (progress: UpdateProgress) => void): Promise<void> {
  const update = pendingUpdate;
  if (!update) throw new Error("Não há atualização para instalar.");
  let total: number | undefined;
  let received = 0;
  try {
    await update.downloadAndInstall((event) => {
      if (event.event === "Started") {
        total = event.data.contentLength;
        onProgress({ phase: "download", percent: total ? 0 : null });
        return;
      }
      if (event.event === "Progress") {
        received += event.data.chunkLength;
        onProgress({
          phase: "download",
          percent: total ? Math.min(100, Math.round((received / total) * 100)) : null,
        });
        return;
      }
      onProgress({ phase: "install" });
    });
  } catch {
    throw new Error("Não foi possível instalar a atualização.");
  }
  pendingUpdate = null;
}

export async function relaunchApp(): Promise<void> {
  if (!inTauri()) return;
  const { relaunch } = await import("@tauri-apps/plugin-process");
  await relaunch();
}

export function errorMessage(error: unknown): string {
  if (typeof error === "string" && error.trim()) return error;
  if (error instanceof Error && error.message.trim()) return error.message;
  return "Algo deu errado.";
}
