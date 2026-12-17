import { useEffect, useMemo, useRef, useState } from "react";
import {
  createEmulator,
  createGame,
  deleteEmulator,
  deleteGame,
  errorMessage,
  coverUrl,
  fetchCovers,
  gameToInput,
  installCatalogEmulator,
  importRoms,
  launchEmulator,
  checkAppUpdate,
  dismissAppUpdate,
  installAppUpdate,
  launchGame,
  listEmulatorCatalog,
  listEmulatorProfiles,
  listEmulators,
  listGames,
  onInstallProgress,
  pickPath,
  relaunchApp,
  toggleFullscreen,
  updateEmulator,
  updateGame,
  type CatalogEmulator,
  type CoverFetchResult,
  type ImportRomsResult,
  type Emulator,
  type EmulatorInput,
  type EmulatorProfile,
  type Game,
  type GameInput,
  type GameKind,
} from "./api/launcher";
import { Carousel } from "./components/Carousel";
import { ConsoleMenu, type MenuEntry } from "./components/ConsoleMenu";
import { CoverFace } from "./components/CoverFace";
import { EmulatorForm, EmulatorPanel } from "./components/EmulatorPanel";
import { GameForm } from "./components/GameForm";
import { ImportFolder } from "./components/ImportFolder";
import { SystemFace, systemCover } from "./components/SystemFace";
import { PadIcon } from "./components/PadIcon";
import { activateFocused, cycleFocus, focusables, padScope, stepSelect } from "./input/focus";
import { useGamepad } from "./input/useGamepad";
import {
  buildSystems,
  gamesForSystem,
  playedLabel,
  systemKey,
  type ConsoleSystem,
} from "./systems";

type Screen = "systems" | "games" | "emulators";
type InputDevice = "pc" | "pad";
type Editor =
  | { kind: "game"; mode: GameKind; game: Game | null }
  | { kind: "emulator"; emulator: Emulator | null }
  | { kind: "import" };
type Pending = {
  message: string;
  run: () => Promise<void>;
};
type UpdateNotice =
  | { kind: "ready"; version: string; notes: string | null }
  | { kind: "progress"; label: string; title?: string }
  | { kind: "message"; text: string; title?: string };

export default function App() {
  const [games, setGames] = useState<Game[]>([]);
  const [emulators, setEmulators] = useState<Emulator[]>([]);
  const [profiles, setProfiles] = useState<EmulatorProfile[]>([]);
  const [catalog, setCatalog] = useState<CatalogEmulator[]>([]);
  const [installing, setInstalling] = useState<Record<string, string>>({});
  const [ready, setReady] = useState(false);
  const [screen, setScreen] = useState<Screen>("systems");
  const [returnScreen, setReturnScreen] = useState<Screen>("systems");
  const [systemKeyValue, setSystemKeyValue] = useState("all");
  const [systemCursor, setSystemCursor] = useState(0);
  const [gameCursor, setGameCursor] = useState(0);
  const [query, setQuery] = useState("");
  const [menuOpen, setMenuOpen] = useState(false);
  const [menuIndex, setMenuIndex] = useState(0);
  const [launchingId, setLaunchingId] = useState<string | null>(null);
  const [editor, setEditor] = useState<Editor | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [updateNotice, setUpdateNotice] = useState<UpdateNotice | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [device, setDevice] = useState<InputDevice>("pc");
  const editorRef = useRef(editor);
  const menuOpenRef = useRef(menuOpen);
  const pendingRef = useRef(pending);
  const updateRef = useRef(updateNotice);
  const askedUpdate = useRef(false);
  const installingIds = useRef(new Set<string>());
  editorRef.current = editor;
  menuOpenRef.current = menuOpen;
  pendingRef.current = pending;
  updateRef.current = updateNotice;

  async function refresh() {
    const [nextGames, nextEmulators, nextProfiles, nextCatalog] = await Promise.all([
      listGames(),
      listEmulators(),
      listEmulatorProfiles(),
      listEmulatorCatalog(),
    ]);
    setGames(nextGames);
    setEmulators(nextEmulators);
    setProfiles(nextProfiles);
    setCatalog(nextCatalog);
    return nextGames;
  }

  useEffect(() => {
    let stop = false;
    let unlisten: (() => void) | undefined;
    void onInstallProgress((progress) => {
      if (stop || !installingIds.current.has(progress.profileId)) return;
      const percent =
        progress.phase === "extract"
          ? "Extraindo…"
          : progress.total
            ? `Baixando… ${Math.min(100, Math.round((progress.received / progress.total) * 100))}%`
            : "Baixando…";
      setInstalling((current) => ({ ...current, [progress.profileId]: percent }));
    }).then((done) => {
      if (stop) done();
      else unlisten = done;
    });
    return () => {
      stop = true;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    let active = true;
    refresh()
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      })
      .finally(() => {
        if (active) setReady(true);
      });
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    if (!ready || askedUpdate.current) return;
    askedUpdate.current = true;
    let active = true;
    void checkAppUpdate()
      .then((update) => {
        if (!active || !update || updateRef.current) return;
        setUpdateNotice({ kind: "ready", version: update.version, notes: update.notes });
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [ready]);

  const systems = useMemo(() => buildSystems(games, emulators), [games, emulators]);
  const system = systems.find((item) => systemKey(item) === systemKeyValue) ?? systems[0];
  const visibleGames = useMemo(
    () => (system ? gamesForSystem(games, system, query) : []),
    [games, system, query],
  );
  const gameIndex = visibleGames.length === 0 ? 0 : Math.min(gameCursor, visibleGames.length - 1);
  const systemIndex = systems.length === 0 ? 0 : Math.min(systemCursor, systems.length - 1);
  const selectedGame = screen === "games" ? visibleGames[gameIndex] : undefined;
  const focusedSystem = systems[systemIndex];
  const optionsSystem = screen === "systems" ? focusedSystem : system;
  const backgroundSrc =
    screen === "games"
      ? (coverUrl(selectedGame?.coverPath ?? null) ?? (system ? systemCover(system) : null))
      : focusedSystem
        ? (systemCover(focusedSystem) ??
          coverUrl(gamesForSystem(games, focusedSystem, "").find((game) => game.coverPath)?.coverPath ?? null))
        : null;

  const menu = useMemo(
    () => buildMenu(screen, selectedGame, optionsSystem?.kind === "emulator"),
    [screen, selectedGame, optionsSystem],
  );
  const safeMenuIndex = menu.length === 0 ? 0 : Math.min(menuIndex, menu.length - 1);

  function openSystem(next: ConsoleSystem) {
    setSystemKeyValue(systemKey(next));
    setScreen("games");
    setGameCursor(0);
    setQuery("");
    setMenuOpen(false);
  }

  function move(direction: -1 | 1) {
    if (menuOpenRef.current) {
      setMenuIndex((current) => {
        const total = menu.length;
        if (total === 0) return 0;
        return (current + direction + total) % total;
      });
      return;
    }
    if (screen === "emulators") return;
    if (screen === "games") {
      const total = visibleGames.length;
      if (total === 0) return;
      setGameCursor((current) => (current + direction + total) % total);
      return;
    }
    const total = systems.length;
    if (total === 0) return;
    setSystemCursor((current) => (current + direction + total) % total);
  }

  async function confirm() {
    if (menuOpenRef.current) {
      runMenu(safeMenuIndex);
      return;
    }
    if (screen === "systems") {
      const next = systems[systemIndex];
      if (next) openSystem(next);
      return;
    }
    if (screen === "games" && selectedGame) await play(selectedGame.id);
  }

  function back() {
    if (editorRef.current) {
      setEditor(null);
      return;
    }
    if (menuOpenRef.current) {
      setMenuOpen(false);
      return;
    }
    if (screen === "games" && query) {
      setQuery("");
      setGameCursor(0);
      return;
    }
    if (screen === "games" || screen === "emulators") {
      setScreen(screen === "emulators" ? returnScreen : "systems");
      setQuery("");
    }
  }

  function openMenu() {
    setMenuIndex(0);
    setMenuOpen(true);
  }

  async function openEmulator(id: string) {
    setError(null);
    setMenuOpen(false);
    try {
      await launchEmulator(id);
    } catch (cause) {
      setError(errorMessage(cause));
    }
  }

  async function play(id: string) {
    setError(null);
    setMenuOpen(false);
    setLaunchingId(id);
    try {
      await launchGame(id);
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setLaunchingId(null);
    }
  }

  async function saveGame(input: GameInput) {
    const editing = editor?.kind === "game" ? editor.game : null;
    const saved = editing ? await updateGame(editing.id, input) : await createGame(input);
    const nextGames = await refresh();
    const platform = saved.platform.trim();
    const nextSystem: ConsoleSystem =
      saved.kind === "emulated" && saved.emulatorId
        ? {
            kind: "emulator",
            label: platform,
            count: 0,
            emulatorId: saved.emulatorId,
            profileId: "",
          }
        : platform
          ? { kind: "platform", label: platform, count: 0 }
          : { kind: "all", label: "Todos", count: nextGames.length };
    const list = gamesForSystem(nextGames, nextSystem, "");
    setSystemKeyValue(systemKey(nextSystem));
    setScreen("games");
    setQuery("");
    setGameCursor(Math.max(0, list.findIndex((game) => game.id === saved.id)));
    setEditor(null);
    setMenuOpen(false);
  }

  async function saveEmulator(input: EmulatorInput) {
    const editing = editor?.kind === "emulator" ? editor.emulator : null;
    if (editing) await updateEmulator(editing.id, input);
    else await createEmulator(input);
    await refresh();
    setEditor(null);
    setMenuOpen(false);
  }

  function removeGame(game: Game) {
    setPending({
      message: "Tirar este jogo da biblioteca? Os arquivos no disco continuam lá.",
      run: async () => {
        setError(null);
        setMenuOpen(false);
        try {
          await deleteGame(game.id);
          await refresh();
        } catch (cause) {
          setError(errorMessage(cause));
        }
      },
    });
  }

  async function acceptPending() {
    const current = pendingRef.current;
    if (!current) return;
    pendingRef.current = null;
    setPending(null);
    await current.run();
  }

  function dismissPending() {
    pendingRef.current = null;
    setPending(null);
  }

  function dismissUpdate() {
    if (updateRef.current?.kind === "progress") return;
    updateRef.current = null;
    setUpdateNotice(null);
    void dismissAppUpdate();
  }

  async function importFolder(emulatorId: string) {
    if (updateRef.current?.kind === "progress") return;
    setEditor(null);
    setMenuOpen(false);
    setError(null);
    let folder: string | null;
    try {
      folder = await pickPath("directory");
    } catch (cause) {
      setUpdateNotice({ kind: "message", title: "Importar", text: errorMessage(cause) });
      return;
    }
    if (!folder) return;
    setUpdateNotice({ kind: "progress", title: "Importar", label: "Lendo a pasta…" });
    try {
      const result = await importRoms(emulatorId, folder);
      await refresh();
      setUpdateNotice({ kind: "message", title: "Importar", text: importSummary(result) });
    } catch (cause) {
      setUpdateNotice({ kind: "message", title: "Importar", text: errorMessage(cause) });
    }
  }

  async function downloadCovers(emulatorId: string) {
    if (updateRef.current?.kind === "progress") return;
    setMenuOpen(false);
    setUpdateNotice({ kind: "progress", title: "Capas", label: "Baixando capas…" });
    try {
      const result = await fetchCovers(emulatorId, (progress) => {
        setUpdateNotice({
          kind: "progress",
          title: "Capas",
          label: `Baixando capas… ${progress.done} de ${progress.total}`,
        });
      });
      await refresh();
      setUpdateNotice({ kind: "message", title: "Capas", text: coverSummary(result) });
    } catch (cause) {
      await refresh().catch(() => {});
      setUpdateNotice({ kind: "message", title: "Capas", text: errorMessage(cause) });
    }
  }

  async function lookForUpdate() {
    askedUpdate.current = true;
    setMenuOpen(false);
    setUpdateNotice({ kind: "progress", label: "Buscando atualização…" });
    try {
      const update = await checkAppUpdate();
      if (!update) {
        setUpdateNotice({ kind: "message", text: "Você já está na versão mais recente." });
        return;
      }
      setUpdateNotice({ kind: "ready", version: update.version, notes: update.notes });
    } catch (cause) {
      setUpdateNotice({ kind: "message", text: errorMessage(cause) });
    }
  }

  async function applyUpdate() {
    if (updateRef.current?.kind !== "ready") return;
    setUpdateNotice({ kind: "progress", label: "Baixando…" });
    try {
      await installAppUpdate((progress) => {
        if (progress.phase === "install") {
          setUpdateNotice({ kind: "progress", label: "Instalando…" });
          return;
        }
        setUpdateNotice({
          kind: "progress",
          label: progress.percent === null ? "Baixando…" : `Baixando… ${progress.percent}%`,
        });
      });
      setUpdateNotice({ kind: "progress", label: "Instalando…" });
      try {
        await relaunchApp();
      } catch {
        // No Windows o instalador fecha o Cabinet e abre de novo.
      }
    } catch (cause) {
      setUpdateNotice({ kind: "message", text: errorMessage(cause) });
    }
  }

  async function toggleFavorite(game: Game) {
    setError(null);
    setMenuOpen(false);
    try {
      const input = gameToInput(game);
      input.favorite = !game.favorite;
      await updateGame(game.id, input);
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    }
  }

  async function installOne(profileId: string) {
    setError(null);
    installingIds.current.add(profileId);
    setInstalling((current) => ({ ...current, [profileId]: "Baixando…" }));
    try {
      await installCatalogEmulator(profileId);
      await refresh();
      return true;
    } catch (cause) {
      setError(errorMessage(cause));
      return false;
    } finally {
      installingIds.current.delete(profileId);
      setInstalling((current) => {
        const next = { ...current };
        delete next[profileId];
        return next;
      });
    }
  }

  async function installAll() {
    for (const item of catalog) {
      if (item.ready) continue;
      const ok = await installOne(item.id);
      if (!ok) return;
    }
  }

  function removeEmulator(emulator: Emulator) {
    setPending({
      message: "Remover este emulador da biblioteca?",
      run: async () => {
        setError(null);
        try {
          await deleteEmulator(emulator.id);
          await refresh();
        } catch (cause) {
          setError(errorMessage(cause));
        }
      },
    });
  }

  function runMenu(entryIndex: number) {
    const entry = menu[entryIndex];
    if (!entry) return;
    if (entry.id === "play" && selectedGame) {
      void play(selectedGame.id);
      return;
    }
    if (entry.id === "add-native") {
      setMenuOpen(false);
      setEditor({ kind: "game", mode: "native", game: null });
      return;
    }
    if (entry.id === "add-emulated") {
      setMenuOpen(false);
      setEditor({ kind: "game", mode: "emulated", game: null });
      return;
    }
    if (entry.id === "import-roms") {
      setMenuOpen(false);
      if (updateRef.current?.kind === "progress") return;
      if (emulators.length === 0) {
        setUpdateNotice({
          kind: "message",
          title: "Importar",
          text: "Cadastre um emulador antes de importar.",
        });
        return;
      }
      if (optionsSystem?.kind === "emulator") {
        void importFolder(optionsSystem.emulatorId);
        return;
      }
      if (emulators.length === 1) {
        void importFolder(emulators[0].id);
        return;
      }
      setEditor({ kind: "import" });
      return;
    }
    if (entry.id === "edit" && selectedGame) {
      setMenuOpen(false);
      setEditor({ kind: "game", mode: selectedGame.kind, game: selectedGame });
      return;
    }
    if (entry.id === "favorite" && selectedGame) {
      void toggleFavorite(selectedGame);
      return;
    }
    if (entry.id === "remove" && selectedGame) {
      void removeGame(selectedGame);
      return;
    }
    if (entry.id === "emulators") {
      setReturnScreen(screen === "emulators" ? returnScreen : screen);
      setScreen("emulators");
      setMenuOpen(false);
      setQuery("");
      return;
    }
    if (entry.id === "add-emulator") {
      setMenuOpen(false);
      setEditor({ kind: "emulator", emulator: null });
      return;
    }
    if (entry.id === "covers" && optionsSystem?.kind === "emulator") {
      void downloadCovers(optionsSystem.emulatorId);
      return;
    }
    if (entry.id === "launch-emulator" && optionsSystem?.kind === "emulator") {
      void openEmulator(optionsSystem.emulatorId);
      return;
    }
    if (entry.id === "options" && optionsSystem?.kind === "emulator") {
      const emulator = emulators.find((item) => item.id === optionsSystem.emulatorId);
      if (!emulator) return;
      setMenuOpen(false);
      setEditor({ kind: "emulator", emulator });
      return;
    }
    if (entry.id === "update") void lookForUpdate();
  }

  const actions = useRef({ move, confirm, back, openMenu, setQuery, setGameCursor });
  actions.current = { move, confirm, back, openMenu, setQuery, setGameCursor };
  const updateActions = useRef({ dismiss: dismissUpdate });
  updateActions.current = { dismiss: dismissUpdate };

  const padConnected = useGamepad((command) => {
    setDevice("pad");
    if (updateRef.current) {
      if (updateRef.current.kind === "progress") return;
      const root = padScope("update");
      if (command.kind === "back") updateActions.current.dismiss();
      else if (command.kind === "confirm") activateFocused(root);
      else if (command.kind === "move") cycleFocus(root, command.direction);
      return;
    }
    if (pendingRef.current) {
      const root = padScope("confirm");
      if (command.kind === "back") dismissPending();
      else if (command.kind === "confirm") activateFocused(root);
      else if (command.kind === "move") cycleFocus(root, command.direction);
      return;
    }
    if (editorRef.current) {
      const root = padScope("editor");
      if (command.kind === "back") actions.current.back();
      else if (command.kind === "confirm") activateFocused(root);
      else if (command.kind === "move") {
        if (command.axis === "x" && stepSelect(command.direction)) return;
        cycleFocus(root, command.direction);
      }
      return;
    }
    if (menuOpenRef.current) {
      if (command.kind === "move" && command.axis === "y") actions.current.move(command.direction);
      else if (command.kind === "confirm") void actions.current.confirm();
      else if (command.kind === "back") actions.current.back();
      else if (command.kind === "menu") actions.current.openMenu();
      return;
    }
    if (screen === "emulators") {
      const root = padScope("emulators");
      if (command.kind === "move") cycleFocus(root, command.direction);
      else if (command.kind === "confirm") activateFocused(root);
      else if (command.kind === "back") actions.current.back();
      else if (command.kind === "menu") actions.current.openMenu();
      return;
    }
    if (command.kind === "move" && command.axis === "x") actions.current.move(command.direction);
    else if (command.kind === "shoulder") actions.current.move(command.direction);
    else if (command.kind === "confirm") void actions.current.confirm();
    else if (command.kind === "back") actions.current.back();
    else if (command.kind === "menu") actions.current.openMenu();
  });

  useEffect(() => {
    if (!padConnected) setDevice("pc");
  }, [padConnected]);

  useEffect(() => {
    const usePc = () => setDevice("pc");
    const onPointer = (event: PointerEvent) => {
      if (event.pointerType === "mouse" || event.pointerType === "pen") usePc();
    };
    window.addEventListener("keydown", usePc);
    window.addEventListener("pointerdown", onPointer);
    window.addEventListener("wheel", usePc, { passive: true });
    return () => {
      window.removeEventListener("keydown", usePc);
      window.removeEventListener("pointerdown", onPointer);
      window.removeEventListener("wheel", usePc);
    };
  }, []);

  useEffect(() => {
    if (!pending) return;
    focusables(padScope("confirm"))
      .find((element) => element.classList.contains("primary"))
      ?.focus();
  }, [pending]);

  useEffect(() => {
    if (!updateNotice || updateNotice.kind === "progress") return;
    focusables(padScope("update"))
      .find((element) => element.classList.contains("primary"))
      ?.focus();
  }, [updateNotice]);

  useEffect(() => {
    if (screen !== "emulators" || editor || menuOpen || pending || updateNotice) return;
    const root = padScope("emulators");
    const active = document.activeElement;
    if (root && active instanceof HTMLElement && root.contains(active)) return;
    focusables(root)[0]?.focus();
  }, [screen, editor, menuOpen, pending, updateNotice, emulators]);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key === "F11") {
        event.preventDefault();
        void toggleFullscreen().catch((cause: unknown) => setError(errorMessage(cause)));
        return;
      }
      if (updateRef.current) {
        if (updateRef.current.kind === "progress") {
          event.preventDefault();
          return;
        }
        const root = padScope("update");
        if (event.key === "Escape") {
          event.preventDefault();
          updateActions.current.dismiss();
          return;
        }
        if (event.key === "Enter") {
          event.preventDefault();
          activateFocused(root);
          return;
        }
        if (event.key === "ArrowUp" || event.key === "ArrowLeft") {
          event.preventDefault();
          cycleFocus(root, -1);
          return;
        }
        if (event.key === "ArrowDown" || event.key === "ArrowRight") {
          event.preventDefault();
          cycleFocus(root, 1);
          return;
        }
        return;
      }
      if (pendingRef.current) {
        const root = padScope("confirm");
        if (event.key === "Escape") {
          event.preventDefault();
          dismissPending();
          return;
        }
        if (event.key === "Enter") {
          event.preventDefault();
          activateFocused(root);
          return;
        }
        if (event.key === "ArrowUp" || event.key === "ArrowLeft") {
          event.preventDefault();
          cycleFocus(root, -1);
          return;
        }
        if (event.key === "ArrowDown" || event.key === "ArrowRight") {
          event.preventDefault();
          cycleFocus(root, 1);
          return;
        }
        return;
      }
      if (editorRef.current) {
        if (event.key === "Escape") {
          event.preventDefault();
          setEditor(null);
          return;
        }
        if (!isField(event.target)) {
          const root = padScope("editor");
          if (event.key === "ArrowUp" || event.key === "ArrowLeft") {
            event.preventDefault();
            cycleFocus(root, -1);
            return;
          }
          if (event.key === "ArrowDown" || event.key === "ArrowRight") {
            event.preventDefault();
            cycleFocus(root, 1);
            return;
          }
        }
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        actions.current.back();
        return;
      }
      if (event.key === "ContextMenu" || event.key === "F1") {
        event.preventDefault();
        actions.current.openMenu();
        return;
      }
      if (menuOpenRef.current && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
        event.preventDefault();
        actions.current.move(event.key === "ArrowUp" ? -1 : 1);
        return;
      }
      if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
        event.preventDefault();
        if (menuOpenRef.current) return;
        actions.current.move(event.key === "ArrowLeft" ? -1 : 1);
        return;
      }
      if (event.key === "Enter") {
        event.preventDefault();
        void actions.current.confirm();
        return;
      }
      if (menuOpenRef.current || editorRef.current || screen !== "games") return;
      if (event.key === "Backspace") {
        event.preventDefault();
        actions.current.setQuery((current) => current.slice(0, -1));
        actions.current.setGameCursor(0);
        return;
      }
      if (event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
        actions.current.setQuery((current) => current + event.key);
        actions.current.setGameCursor(0);
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [screen]);

  const emptyCopy = !ready
    ? "Abrindo a biblioteca…"
    : query.trim()
      ? "Nada com esse nome."
      : system?.kind === "favorites"
        ? "Nenhum favorito ainda."
        : "Nenhum jogo ainda. Abra o menu para adicionar.";

  const title =
    screen === "emulators"
      ? "Emuladores"
      : screen === "games"
        ? (selectedGame?.title ?? system?.label ?? "Jogos")
        : (focusedSystem?.label ?? "Sistemas");
  const kicker =
    screen === "games"
      ? (selectedGame?.platform.trim() || system?.label || "Jogo")
      : screen === "systems"
        ? "Sistema"
        : "Biblioteca";
  const detail =
    screen === "games" && selectedGame
      ? launchingId === selectedGame.id
        ? "Abrindo…"
        : playedLabel(selectedGame)
      : screen === "systems" && focusedSystem
        ? countLabel(focusedSystem.count)
        : "";

  return (
    <div className={menuOpen ? "console menu-open" : "console"}>
      <div className="console-bg" aria-hidden="true">
        {backgroundSrc ? <img src={backgroundSrc} alt="" /> : null}
      </div>
      <div className="console-shade" />
      {error ? <p className="banner console-banner">{error}</p> : null}
      {screen === "emulators" ? (
        <div className="console-scroll">
          <p className="console-kicker">{kicker}</p>
          <h1 className="console-title">{title}</h1>
          <EmulatorPanel
            emulators={emulators}
            catalog={catalog}
            installing={installing}
            query=""
            onInstall={(profileId) => void installOne(profileId)}
            onInstallAll={() => void installAll()}
            onLaunch={(emulator) => void openEmulator(emulator.id)}
            onEdit={(emulator) => setEditor({ kind: "emulator", emulator })}
            onDelete={(emulator) => void removeEmulator(emulator)}
          />
        </div>
      ) : (
        <div className="console-body">
          {screen === "systems" ? (
            <Carousel
              items={systems}
              index={systemIndex}
              step={280}
              getKey={systemKey}
              getLabel={(item) => item.label}
              onSelect={setSystemCursor}
              onConfirm={(at) => {
                const next = systems[at];
                if (next) openSystem(next);
              }}
              render={(item) => <SystemFace system={item} />}
            />
          ) : visibleGames.length === 0 ? (
            <p className="empty console-empty">{emptyCopy}</p>
          ) : (
            <Carousel
              items={visibleGames}
              index={gameIndex}
              step={230}
              getKey={(game) => game.id}
              getLabel={(game) => game.title}
              onSelect={setGameCursor}
              onConfirm={(at) => {
                const game = visibleGames[at];
                if (game) void play(game.id);
              }}
              render={(game) => <CoverFace game={game} />}
            />
          )}
          <div className="console-copy">
            <p className="console-kicker">{kicker}</p>
            <h1 className="console-title">{title}</h1>
            {detail ? <p className="console-detail">{detail}</p> : null}
            {screen === "games" && query ? <p className="console-query">Busca: {query}</p> : null}
          </div>
        </div>
      )}
      <footer className="hints">
        {device === "pad" ? (
          <>
            {screen !== "emulators" ? (
              <span>
                <PadIcon name="dpad" /> passar
              </span>
            ) : null}
            {screen !== "emulators" ? (
              <span>
                <PadIcon name="a" /> {screen === "systems" ? "entrar" : "jogar"}
              </span>
            ) : (
              <span>
                <PadIcon name="a" /> escolher
              </span>
            )}
            {screen !== "systems" || menuOpen || editor || pending || (updateNotice && updateNotice.kind !== "progress") ? (
              <span>
                <PadIcon name="b" /> voltar
              </span>
            ) : null}
            <button type="button" className="hint-button" aria-label="Menu" onClick={openMenu}>
              <PadIcon name="menu" />
            </button>
          </>
        ) : (
          <>
            {screen !== "emulators" ? (
              <span>
                <kbd>←</kbd>
                <kbd>→</kbd> passar
              </span>
            ) : null}
            {screen !== "emulators" ? (
              <span>
                <kbd>Enter</kbd> {screen === "systems" ? "entrar" : "jogar"}
              </span>
            ) : null}
            {screen !== "systems" || menuOpen || editor || pending || (updateNotice && updateNotice.kind !== "progress") ? (
              <span>
                <kbd>Esc</kbd> voltar
              </span>
            ) : null}
            <button type="button" className="hint-button" onClick={openMenu}>
              <kbd>Menu</kbd>
            </button>
            <span>
              <kbd>F11</kbd> tela cheia
            </span>
          </>
        )}
      </footer>
      {menuOpen ? (
        <>
          <button type="button" className="menu-catch" aria-label="Fechar menu" onClick={() => setMenuOpen(false)} />
          <ConsoleMenu
            entries={menu}
            index={safeMenuIndex}
            onHover={setMenuIndex}
            onChoose={(entryIndex) => runMenu(entryIndex)}
          />
        </>
      ) : null}
      {editor?.kind === "game" ? (
        <GameForm
          key={editor.game?.id ?? editor.mode}
          mode={editor.mode}
          game={editor.game}
          emulators={emulators}
          profiles={profiles}
          onClose={() => setEditor(null)}
          onSave={saveGame}
          onRequestEmulator={() => {
            setReturnScreen(screen === "emulators" ? returnScreen : screen);
            setScreen("emulators");
            setEditor({ kind: "emulator", emulator: null });
          }}
        />
      ) : null}
      {editor?.kind === "import" ? (
        <ImportFolder
          emulators={emulators}
          onClose={() => setEditor(null)}
          onChoose={(emulatorId) => void importFolder(emulatorId)}
        />
      ) : null}
      {editor?.kind === "emulator" ? (
        <EmulatorForm
          key={editor.emulator?.id ?? "new-emulator"}
          emulator={editor.emulator}
          profiles={profiles}
          padConnected={padConnected}
          onClose={() => setEditor(null)}
          onSave={saveEmulator}
        />
      ) : null}
      {updateNotice ? (
        <div
          className="backdrop confirm-backdrop"
          onMouseDown={() => {
            if (updateNotice.kind !== "progress") dismissUpdate();
          }}
        >
          <div
            className="modal"
            role="dialog"
            aria-modal="true"
            aria-label={noticeHeading(updateNotice)}
            data-pad-scope="update"
            onMouseDown={(event) => event.stopPropagation()}
          >
            <div className="modal-head">
              <h2>{noticeHeading(updateNotice)}</h2>
            </div>
            {updateNotice.kind === "ready" ? (
              <p className="confirm-copy">
                Há uma versão nova. Atualizar agora?
                {updateNotice.notes ? (
                  <>
                    <br />
                    {updateNotice.notes}
                  </>
                ) : null}
              </p>
            ) : null}
            {updateNotice.kind === "progress" ? <p className="confirm-copy">{updateNotice.label}</p> : null}
            {updateNotice.kind === "message" ? <p className="confirm-copy">{updateNotice.text}</p> : null}
            {updateNotice.kind === "ready" ? (
              <div className="form-actions">
                <button type="button" className="ghost" onClick={dismissUpdate}>
                  Agora não
                </button>
                <button type="button" className="primary" onClick={() => void applyUpdate()}>
                  Atualizar
                </button>
              </div>
            ) : null}
            {updateNotice.kind === "message" ? (
              <div className="form-actions">
                <button type="button" className="primary" onClick={dismissUpdate}>
                  Fechar
                </button>
              </div>
            ) : null}
          </div>
        </div>
      ) : null}
      {pending ? (
        <div className="backdrop confirm-backdrop" onMouseDown={dismissPending}>
          <div
            className="modal"
            role="dialog"
            aria-modal="true"
            aria-label="Confirmar"
            data-pad-scope="confirm"
            onMouseDown={(event) => event.stopPropagation()}
          >
            <div className="modal-head">
              <h2>Remover</h2>
            </div>
            <p className="confirm-copy">{pending.message}</p>
            <div className="form-actions">
              <button type="button" className="ghost" onClick={dismissPending}>
                Cancelar
              </button>
              <button type="button" className="primary" onClick={() => void acceptPending()}>
                Remover
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}

function noticeHeading(notice: UpdateNotice): string {
  if (notice.kind === "ready") return `Nova versão ${notice.version}`;
  return notice.title ?? "Atualização";
}

function importSummary(result: ImportRomsResult): string {
  if (result.added === 0 && result.skipped === 0) return "Nenhuma ROM desse emulador nessa pasta.";
  const already =
    result.skipped === 1 ? "1 já estava na biblioteca." : `${result.skipped} já estavam na biblioteca.`;
  if (result.added === 0) return `Nenhum jogo novo. ${already}`;
  const added = result.added === 1 ? "1 jogo adicionado." : `${result.added} jogos adicionados.`;
  if (result.skipped === 0) return added;
  return `${added} ${already}`;
}

function coverSummary(result: CoverFetchResult): string {
  if (result.found === 0 && result.missing === 0) return "Nenhuma capa nova.";
  const capas = result.found === 1 ? "1 capa" : `${result.found} capas`;
  const missing = result.missing === 1 ? "1 sem correspondência" : `${result.missing} sem correspondência`;
  return `${capas}. ${missing}.`;
}

function buildMenu(screen: Screen, game: Game | undefined, emulatorSystem: boolean): MenuEntry[] {
  if (screen === "emulators") {
    return [
      { id: "add-emulator", label: "Novo emulador" },
      { id: "update", label: "Buscar atualização" },
    ];
  }
  const entries: MenuEntry[] = [
    { id: "add-native", label: "Adicionar jogo" },
    { id: "add-emulated", label: "Adicionar emulado" },
    { id: "import-roms", label: "Importar pasta" },
  ];
  if (screen === "games" && game) {
    entries.unshift({ id: "play", label: "Jogar" });
    entries.push(
      { id: "edit", label: "Editar" },
      { id: "favorite", label: game.favorite ? "Tirar dos favoritos" : "Favoritar" },
      { id: "remove", label: "Remover" },
    );
  }
  entries.push({ id: "emulators", label: "Emuladores" });
  if (emulatorSystem) {
    entries.push({ id: "covers", label: "Baixar capas" });
    entries.push({ id: "launch-emulator", label: "Abrir emulador" });
    entries.push({ id: "options", label: "Opções" });
  }
  entries.push({ id: "update", label: "Buscar atualização" });
  return entries;
}

function countLabel(count: number): string {
  return count === 1 ? "1 jogo" : `${count} jogos`;
}

function isField(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || target.isContentEditable;
}
