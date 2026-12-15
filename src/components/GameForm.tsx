import { useState, type FormEvent } from "react";
import {
  createEmulator,
  defaultEmulatorOptions,
  errorMessage,
  pickPath,
  type Emulator,
  type EmulatorProfile,
  type Game,
  type GameInput,
  type GameKind,
} from "../api/launcher";
import { Field, Modal, PathField } from "./Field";

export function GameForm({
  mode,
  game,
  emulators,
  profiles,
  onClose,
  onSave,
  onRequestEmulator,
}: {
  mode: GameKind;
  game: Game | null;
  emulators: Emulator[];
  profiles: EmulatorProfile[];
  onClose: () => void;
  onSave: (input: GameInput) => Promise<void>;
  onRequestEmulator: () => void;
}) {
  const [title, setTitle] = useState(game?.title ?? "");
  const [platform, setPlatform] = useState(initialPlatform(game, mode, emulators));
  const [exePath, setExePath] = useState(game?.exePath ?? "");
  const [argumentText, setArgumentText] = useState(game?.arguments ?? "");
  const [romPath, setRomPath] = useState(game?.romPath ?? "");
  const [choice, setChoice] = useState(initialChoice(game, emulators));
  const [emulatorExe, setEmulatorExe] = useState("");
  const [workingDir, setWorkingDir] = useState(game?.workingDir ?? "");
  const [cover, setCover] = useState(game?.coverPath ?? "");
  const [favorite, setFavorite] = useState(game?.favorite ?? false);
  const [localError, setLocalError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const titleText = game ? "Editar jogo" : mode === "native" ? "Novo jogo" : "Novo jogo emulado";
  const installedIds = new Set(emulators.map((item) => item.profileId).filter(Boolean));
  const catalog = profiles.filter((item) => !installedIds.has(item.id));
  const selectedProfile = choice.startsWith("profile:")
    ? profiles.find((item) => item.id === choice.slice("profile:".length))
    : undefined;

  async function choose(
    kind: "executable" | "rom" | "image" | "directory",
    apply: (path: string) => void,
  ) {
    setLocalError(null);
    try {
      const path = await pickPath(kind);
      if (path) apply(path);
    } catch (error) {
      setLocalError(errorMessage(error));
    }
  }

  function selectEmulator(next: string) {
    setChoice(next);
    if (next.startsWith("emu:")) {
      const selected = emulators.find((item) => item.id === next.slice("emu:".length));
      setPlatform((current) => current.trim() || selected?.platform || "");
      return;
    }
    if (next.startsWith("profile:")) {
      const selected = profiles.find((item) => item.id === next.slice("profile:".length));
      if (selected) setPlatform(selected.platform);
    }
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    setLocalError(null);
    setSaving(true);
    try {
      const emulatorId = mode === "emulated" ? await resolveEmulator() : null;
      const input: GameInput = {
        title,
        platform,
        kind: mode,
        exePath: emptyToNull(exePath),
        romPath: emptyToNull(romPath),
        emulatorId,
        arguments: emptyToNull(argumentText),
        workingDir: emptyToNull(workingDir),
        coverSource: emptyToNull(cover),
        favorite,
      };
      await onSave(input);
    } catch (error) {
      setLocalError(errorMessage(error));
      setSaving(false);
    }
  }

  async function resolveEmulator(): Promise<string> {
    if (choice.startsWith("emu:")) return choice.slice("emu:".length);
    if (!selectedProfile) throw new Error("Escolha um emulador.");
    const created = await createEmulator({
      name: selectedProfile.name,
      exePath: emulatorExe,
      argumentsTemplate: selectedProfile.template,
      workingDir: null,
      platform: platform.trim() || selectedProfile.platform,
      profileId: selectedProfile.id,
      options: defaultEmulatorOptions(),
    });
    return created.id;
  }

  return (
    <Modal title={titleText} onClose={onClose}>
      <form onSubmit={submit} className="form">
        <Field label="Nome">
          <input value={title} onChange={(event) => setTitle(event.target.value)} autoFocus />
        </Field>
        <Field label="Plataforma" hint="PC, PlayStation 2, ou o nome que você quiser.">
          <input value={platform} onChange={(event) => setPlatform(event.target.value)} />
        </Field>
        {mode === "native" ? (
          <>
            <PathField
              label="Executável"
              value={exePath}
              placeholder="Caminho do .exe"
              onChange={setExePath}
              onPick={() => void choose("executable", setExePath)}
            />
            <Field label="Argumentos" hint="Separe por espaço. Use aspas se um argumento tiver espaço.">
              <input value={argumentText} onChange={(event) => setArgumentText(event.target.value)} />
            </Field>
          </>
        ) : (
          <>
            {emulators.length === 0 && catalog.length === 0 ? (
              <p className="note">
                Ainda não há emulador.{" "}
                <button type="button" className="text-button" onClick={onRequestEmulator}>
                  Cadastrar emulador
                </button>
              </p>
            ) : (
              <Field label="Emulador">
                <select value={choice} onChange={(event) => selectEmulator(event.target.value)}>
                  <option value="">Escolher</option>
                  {emulators.length > 0 ? (
                    <optgroup label="Biblioteca">
                      {emulators.map((item) => (
                        <option key={item.id} value={`emu:${item.id}`}>
                          {item.name}
                        </option>
                      ))}
                    </optgroup>
                  ) : null}
                  {catalog.length > 0 ? (
                    <optgroup label="Catálogo">
                      {catalog.map((item) => (
                        <option key={item.id} value={`profile:${item.id}`}>
                          {item.name}
                        </option>
                      ))}
                    </optgroup>
                  ) : null}
                </select>
              </Field>
            )}
            {selectedProfile ? (
              <PathField
                label="Executável do emulador"
                value={emulatorExe}
                placeholder="O executável que você já instalou"
                onChange={setEmulatorExe}
                onPick={() => void choose("executable", setEmulatorExe)}
              />
            ) : null}
            <PathField
              label="ROM ou ISO"
              value={romPath}
              placeholder="Arquivo da ROM ou ISO"
              onChange={setRomPath}
              onPick={() => void choose("rom", setRomPath)}
            />
          </>
        )}
        <PathField
          label="Pasta de trabalho"
          value={workingDir}
          placeholder="Opcional"
          onChange={setWorkingDir}
          onPick={() => void choose("directory", setWorkingDir)}
        />
        <PathField
          label="Capa"
          value={cover}
          placeholder="PNG, JPG ou WebP"
          onChange={setCover}
          onPick={() => void choose("image", setCover)}
        />
        <label className="check">
          <input
            type="checkbox"
            checked={favorite}
            onChange={(event) => setFavorite(event.target.checked)}
          />
          Favorito
        </label>
        {localError ? <p className="form-error">{localError}</p> : null}
        <div className="form-actions">
          <button type="button" className="ghost" onClick={onClose}>
            Cancelar
          </button>
          <button type="submit" className="primary" disabled={saving}>
            {saving ? "Salvando…" : "Salvar"}
          </button>
        </div>
      </form>
    </Modal>
  );
}

function initialChoice(game: Game | null, emulators: Emulator[]): string {
  if (game?.emulatorId) return `emu:${game.emulatorId}`;
  if (!game && emulators.length === 1) return `emu:${emulators[0].id}`;
  return "";
}

function initialPlatform(game: Game | null, mode: GameKind, emulators: Emulator[]): string {
  if (game) return game.platform;
  if (mode === "emulated" && emulators.length === 1) return emulators[0].platform;
  return "";
}

function emptyToNull(value: string): string | null {
  const trimmed = value.trim();
  return trimmed ? trimmed : null;
}
