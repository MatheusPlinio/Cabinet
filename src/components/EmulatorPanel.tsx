import { useState, type FormEvent } from "react";
import { emulatorArt } from "../assets/emulators";
import {
  defaultEmulatorOptions,
  errorMessage,
  pickPath,
  type CatalogEmulator,
  type Emulator,
  type EmulatorInput,
  type EmulatorOptions,
  type EmulatorProfile,
} from "../api/launcher";
import { Field, Modal, PathField } from "./Field";

export function EmulatorPanel({
  emulators,
  catalog,
  installing,
  query,
  onInstall,
  onInstallAll,
  onLaunch,
  onEdit,
  onDelete,
}: {
  emulators: Emulator[];
  catalog: CatalogEmulator[];
  installing: Record<string, string>;
  query: string;
  onInstall: (profileId: string) => void;
  onInstallAll: () => void;
  onLaunch: (emulator: Emulator) => void;
  onEdit: (emulator: Emulator) => void;
  onDelete: (emulator: Emulator) => void;
}) {
  const needle = query.trim().toLowerCase();
  const busy = Object.keys(installing).length > 0;
  const catalogIds = new Set(catalog.map((item) => item.emulatorId).filter((id): id is string => Boolean(id)));
  const manual = emulators.filter((item) => {
    if (catalogIds.has(item.id)) return false;
    if (!needle) return true;
    return item.name.toLowerCase().includes(needle) || item.platform.toLowerCase().includes(needle);
  });
  const visibleCatalog = catalog.filter((item) => {
    if (!needle) return true;
    return item.name.toLowerCase().includes(needle) || item.platform.toLowerCase().includes(needle);
  });
  const pendingInstall = catalog.some((item) => !item.ready);

  return (
    <div data-pad-scope="emulators">
      {pendingInstall ? (
        <div className="catalog-toolbar">
          <button type="button" className="primary" disabled={busy} onClick={onInstallAll}>
            Instalar todos
          </button>
        </div>
      ) : null}
      <ul className="emu-list">
        {visibleCatalog.map((item) => {
          const art = emulatorArt(item.id);
          const installed = item.emulatorId ? emulators.find((emulator) => emulator.id === item.emulatorId) : undefined;
          const progress = installing[item.id];
          const face = (
            <>
              {art ? <img className="emu-cover" src={art.cover} alt="" /> : null}
              <div>
                <strong>{item.name}</strong>
                <p>{item.platform}</p>
                <p className="meta">
                  {item.ready ? "Instalado" : item.emulatorId ? "Executável não encontrado" : "Pacote oficial"}
                </p>
              </div>
            </>
          );
          return (
            <li key={item.id} className="emu-row">
              {item.ready && installed ? (
                <button type="button" className="emu-main emu-launch" onClick={() => onLaunch(installed)}>
                  {face}
                </button>
              ) : (
                <div className="emu-main">{face}</div>
              )}
              <div className="hero-actions">
                {item.ready && installed ? (
                  <button type="button" className="ghost" onClick={() => onEdit(installed)}>
                    Opções
                  </button>
                ) : (
                  <button type="button" className="primary" disabled={busy} onClick={() => onInstall(item.id)}>
                    {progress ?? (item.emulatorId ? "Reinstalar" : "Instalar")}
                  </button>
                )}
                {installed ? (
                  <button type="button" className="ghost danger" disabled={busy} onClick={() => onDelete(installed)}>
                    Remover
                  </button>
                ) : null}
              </div>
            </li>
          );
        })}
        {manual.map((item) => {
          const art = emulatorArt(item.profileId);
          return (
            <li key={item.id} className="emu-row">
              <div className="emu-main">
                {art ? <img className="emu-icon" src={art.icon} alt="" /> : null}
                <div>
                  <strong>{item.name}</strong>
                  <p>{item.platform || "Sem plataforma"}</p>
                  <p className="meta">{item.argumentsTemplate}</p>
                </div>
              </div>
              <div className="hero-actions">
                <button type="button" className="ghost" onClick={() => onEdit(item)}>
                  Opções
                </button>
                <button type="button" className="ghost danger" onClick={() => onDelete(item)}>
                  Remover
                </button>
              </div>
            </li>
          );
        })}
      </ul>
      {needle && visibleCatalog.length === 0 && manual.length === 0 ? (
        <p className="empty">Nenhum emulador com esse nome.</p>
      ) : null}
    </div>
  );
}

export function EmulatorForm({
  emulator,
  profiles,
  padConnected,
  onClose,
  onSave,
}: {
  emulator: Emulator | null;
  profiles: EmulatorProfile[];
  padConnected: boolean;
  onClose: () => void;
  onSave: (input: EmulatorInput) => Promise<void>;
}) {
  const [profileId, setProfileId] = useState(emulator?.profileId ?? "");
  const [name, setName] = useState(emulator?.name ?? "");
  const [exePath, setExePath] = useState(emulator?.exePath ?? "");
  const [template, setTemplate] = useState(emulator?.argumentsTemplate ?? '"{rom}"');
  const [workingDir, setWorkingDir] = useState(emulator?.workingDir ?? "");
  const [platform, setPlatform] = useState(emulator?.platform ?? "");
  const [options, setOptions] = useState<EmulatorOptions>(emulator?.options ?? defaultEmulatorOptions());
  const [localError, setLocalError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const profile = profiles.find((item) => item.id === profileId) ?? null;

  function applyProfile(nextId: string) {
    setProfileId(nextId);
    const next = profiles.find((item) => item.id === nextId);
    if (!next) return;
    setName(next.name);
    setPlatform(next.platform);
    setTemplate(next.template);
    setOptions((current) => ({
      ...current,
      renderer: next.renderers.some((item) => item.id === current.renderer) ? current.renderer : null,
      core: next.core ? current.core : null,
      scale: next.scale ? current.scale : null,
    }));
  }

  async function choose(
    kind: "executable" | "directory" | "core" | "bios",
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

  function patch(partial: Partial<EmulatorOptions>) {
    setOptions((current) => ({ ...current, ...partial }));
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    setLocalError(null);
    setSaving(true);
    try {
      await onSave({
        name,
        exePath,
        argumentsTemplate: template,
        workingDir: workingDir.trim() ? workingDir.trim() : null,
        platform,
        profileId,
        options: {
          ...options,
          scale: profile?.scales.length || profile?.scale ? options.scale : null,
          renderer: profile?.renderers.length ? options.renderer : null,
          core: profile?.core ? options.core : null,
          fullscreen: profile?.fullscreen ? options.fullscreen : false,
          vsync: profile?.vsync ? options.vsync : true,
          aspect: profile?.aspects.length ? options.aspect : null,
          textureFilter: profile?.filters.length ? options.textureFilter : null,
          volume: profile?.volume ? options.volume : null,
          audioBackend: profile?.audioBackends.length ? options.audioBackend : null,
          audioRate: profile?.audioRates.length ? options.audioRate : null,
          audioBuffer: profile?.audioBuffers.length ? options.audioBuffer : null,
          biosPath: profile?.bios ? options.biosPath : null,
          crop: profile?.crops.length ? options.crop : null,
          displayScale: profile?.displayScales.length ? options.displayScale : null,
          dithering: profile?.dithering.length ? options.dithering : null,
          pgxp: profile?.pgxp ? options.pgxp : null,
          anisotropic: profile?.anisotropic.length ? options.anisotropic : null,
          deinterlace: profile?.deinterlace.length ? options.deinterlace : null,
          audioSync: profile?.audioSync.length ? options.audioSync : null,
          integerScale: profile?.integerScale ? options.integerScale : null,
          interpolation: profile?.interpolation.length ? options.interpolation : null,
          mute: profile?.mute ? options.mute : null,
        },
      });
    } catch (error) {
      setLocalError(errorMessage(error));
      setSaving(false);
    }
  }

  const graphics =
    profile &&
    (profile.fullscreen ||
      profile.vsync ||
      profile.scale ||
      profile.scales.length > 0 ||
      profile.renderers.length > 0 ||
      profile.aspects.length > 0 ||
      profile.filters.length > 0 ||
      profile.crops.length > 0 ||
      profile.displayScales.length > 0 ||
      profile.dithering.length > 0 ||
      profile.pgxp ||
      profile.anisotropic.length > 0 ||
      profile.deinterlace.length > 0 ||
      profile.integerScale ||
      profile.core);
  const audio =
    profile &&
    (profile.volume ||
      profile.audioBackends.length > 0 ||
      profile.audioRates.length > 0 ||
      profile.audioBuffers.length > 0 ||
      profile.audioSync.length > 0 ||
      profile.interpolation.length > 0 ||
      profile.mute);

  return (
    <Modal title={emulator ? "Opções" : "Novo emulador"} onClose={onClose}>
      <form onSubmit={submit} className="form">
        <Field label="Perfil" hint="Preenche nome, plataforma e template. Dá para ajustar depois.">
          <select value={profileId} onChange={(event) => applyProfile(event.target.value)}>
            <option value="">Nenhum</option>
            {profiles.map((item) => (
              <option key={item.id} value={item.id}>
                {item.name}
              </option>
            ))}
          </select>
        </Field>
        <Field label="Nome">
          <input value={name} onChange={(event) => setName(event.target.value)} autoFocus />
        </Field>
        <Field label="Plataforma">
          <input value={platform} onChange={(event) => setPlatform(event.target.value)} />
        </Field>
        <PathField
          label="Executável"
          value={exePath}
          placeholder="Caminho do emulador"
          onChange={setExePath}
          onPick={() => void choose("executable", setExePath)}
        />
        <Field label="Template" hint='Use {rom} onde entra o arquivo. Exemplo: --fullscreen "{rom}"'>
          <input value={template} onChange={(event) => setTemplate(event.target.value)} />
        </Field>
        <PathField
          label="Pasta de trabalho"
          value={workingDir}
          placeholder="Opcional"
          onChange={setWorkingDir}
          onPick={() => void choose("directory", setWorkingDir)}
        />
        {graphics ? <p className="form-section">Vídeo</p> : null}
        {profile?.core ? (
          <PathField
            label="Núcleo"
            value={options.core ?? ""}
            placeholder="DLL do núcleo, opcional"
            onChange={(value) => patch({ core: value })}
            onPick={() => void choose("core", (value) => patch({ core: value }))}
          />
        ) : null}
        {profile?.fullscreen ? (
          <label className="check">
            <input
              type="checkbox"
              checked={options.fullscreen}
              onChange={(event) => patch({ fullscreen: event.target.checked })}
            />
            Tela cheia
          </label>
        ) : null}
        {profile?.vsync ? (
          <label className="check">
            <input
              type="checkbox"
              checked={options.vsync}
              onChange={(event) => patch({ vsync: event.target.checked })}
            />
            VSync
          </label>
        ) : null}
        {profile && profile.scales.length > 0 ? (
          <Field label="Escala interna">
            <select
              value={options.scale ?? ""}
              onChange={(event) => patch({ scale: event.target.value ? Number(event.target.value) : null })}
            >
              <option value="">Padrão do emulador</option>
              {profile.scales.map((scale) => (
                <option key={scale} value={scale}>
                  {scale}x
                </option>
              ))}
            </select>
          </Field>
        ) : profile?.scale ? (
          <Field label="Escala interna">
            <select
              value={options.scale ?? ""}
              onChange={(event) => patch({ scale: event.target.value ? Number(event.target.value) : null })}
            >
              <option value="">Padrão do emulador</option>
              <option value="1">1x</option>
              <option value="2">2x</option>
              <option value="3">3x</option>
              <option value="4">4x</option>
            </select>
          </Field>
        ) : null}
        {profile && profile.aspects.length > 0 ? (
          <Field label="Proporção">
            <select value={options.aspect ?? ""} onChange={(event) => patch({ aspect: event.target.value || null })}>
              <option value="">Padrão do emulador</option>
              {profile.aspects.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.label}
                </option>
              ))}
            </select>
          </Field>
        ) : null}
        {profile && profile.filters.length > 0 ? (
          <Field label="Filtro">
            <select
              value={options.textureFilter ?? ""}
              onChange={(event) => patch({ textureFilter: event.target.value || null })}
            >
              <option value="">Padrão do emulador</option>
              {profile.filters.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.label}
                </option>
              ))}
            </select>
          </Field>
        ) : null}
        {profile && profile.renderers.length > 0 ? (
          <ChoiceField
            label="Renderizador"
            value={options.renderer}
            choices={profile.renderers}
            onChange={(renderer) => patch({ renderer })}
          />
        ) : null}
        {profile && profile.crops.length > 0 ? (
          <ChoiceField label="Corte" value={options.crop} choices={profile.crops} onChange={(crop) => patch({ crop })} />
        ) : null}
        {profile && profile.displayScales.length > 0 ? (
          <ChoiceField
            label="Escala da imagem"
            value={options.displayScale}
            choices={profile.displayScales}
            onChange={(displayScale) => patch({ displayScale })}
          />
        ) : null}
        {profile && profile.dithering.length > 0 ? (
          <ChoiceField
            label="Cor"
            value={options.dithering}
            choices={profile.dithering}
            onChange={(dithering) => patch({ dithering })}
          />
        ) : null}
        {profile?.pgxp ? (
          <TriField label="PGXP" value={options.pgxp} onChange={(pgxp) => patch({ pgxp })} />
        ) : null}
        {profile && profile.anisotropic.length > 0 ? (
          <ChoiceField
            label="Anisotrópico"
            value={options.anisotropic}
            choices={profile.anisotropic}
            onChange={(anisotropic) => patch({ anisotropic })}
          />
        ) : null}
        {profile && profile.deinterlace.length > 0 ? (
          <ChoiceField
            label="Desentrelaçamento"
            value={options.deinterlace}
            choices={profile.deinterlace}
            onChange={(deinterlace) => patch({ deinterlace })}
          />
        ) : null}
        {profile?.integerScale ? (
          <TriField
            label="Escala inteira"
            value={options.integerScale}
            onChange={(integerScale) => patch({ integerScale })}
          />
        ) : null}
        {audio ? <p className="form-section">Áudio</p> : null}
        {profile?.volume ? (
          <Field label="Volume" hint="De 0 a 100. Vazio usa o padrão do emulador.">
            <input
              type="number"
              min={0}
              max={100}
              value={options.volume ?? ""}
              onChange={(event) => patch({ volume: event.target.value === "" ? null : Number(event.target.value) })}
            />
          </Field>
        ) : null}
        {profile && profile.audioBackends.length > 0 ? (
          <Field label="Saída de áudio">
            <select
              value={options.audioBackend ?? ""}
              onChange={(event) => patch({ audioBackend: event.target.value || null })}
            >
              <option value="">Padrão do emulador</option>
              {profile.audioBackends.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.label}
                </option>
              ))}
            </select>
          </Field>
        ) : null}
        {profile && profile.audioRates.length > 0 ? (
          <Field label="Taxa">
            <select
              value={options.audioRate ?? ""}
              onChange={(event) => patch({ audioRate: event.target.value ? Number(event.target.value) : null })}
            >
              <option value="">Padrão do emulador</option>
              {profile.audioRates.map((rate) => (
                <option key={rate} value={rate}>
                  {rate} Hz
                </option>
              ))}
            </select>
          </Field>
        ) : null}
        {profile && profile.audioBuffers.length > 0 ? (
          <Field label="Buffer">
            <select
              value={options.audioBuffer ?? ""}
              onChange={(event) => patch({ audioBuffer: event.target.value ? Number(event.target.value) : null })}
            >
              <option value="">Padrão do emulador</option>
              {profile.audioBuffers.map((buffer) => (
                <option key={buffer} value={buffer}>
                  {buffer} ms
                </option>
              ))}
            </select>
          </Field>
        ) : null}
        {profile && profile.audioSync.length > 0 ? (
          <ChoiceField
            label="Sincronia"
            value={options.audioSync}
            choices={profile.audioSync}
            onChange={(audioSync) => patch({ audioSync })}
          />
        ) : null}
        {profile && profile.interpolation.length > 0 ? (
          <ChoiceField
            label="Interpolação"
            value={options.interpolation}
            choices={profile.interpolation}
            onChange={(interpolation) => patch({ interpolation })}
          />
        ) : null}
        {profile?.mute ? <TriField label="Mudo" value={options.mute} onChange={(mute) => patch({ mute })} /> : null}
        {profile?.bios ? <p className="form-section">BIOS</p> : null}
        {profile?.bios ? (
          <PathField
            label="BIOS"
            value={options.biosPath ?? ""}
            placeholder="Arquivo que já está neste computador"
            onChange={(value) => patch({ biosPath: value })}
            onPick={() => void choose("bios", (value) => patch({ biosPath: value }))}
          />
        ) : null}
        <p className="form-section">Controle</p>
        <label className="check">
          <input
            type="checkbox"
            checked={options.useController}
            onChange={(event) => patch({ useController: event.target.checked })}
          />
          Carregar o controle detectado
        </label>
        <p className="note">{profile?.controllerNote ?? "Este emulador usa o controle XInput na configuração dele. O jogo abre mesmo sem controle."}</p>
        <p className="note">
          {padConnected
            ? "Controle detectado nesta máquina."
            : "Nenhum controle detectado. O jogo abre mesmo assim."}
        </p>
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

function ChoiceField({
  label,
  value,
  choices,
  onChange,
}: {
  label: string;
  value: string | null;
  choices: { id: string; label: string }[];
  onChange: (value: string | null) => void;
}) {
  return (
    <Field label={label}>
      <select value={value ?? ""} onChange={(event) => onChange(event.target.value || null)}>
        <option value="">Padrão do emulador</option>
        {choices.map((item) => (
          <option key={item.id} value={item.id}>
            {item.label}
          </option>
        ))}
      </select>
    </Field>
  );
}

function TriField({
  label,
  value,
  onChange,
}: {
  label: string;
  value: boolean | null;
  onChange: (value: boolean | null) => void;
}) {
  return (
    <Field label={label}>
      <select
        value={value === null ? "" : value ? "true" : "false"}
        onChange={(event) => onChange(event.target.value === "" ? null : event.target.value === "true")}
      >
        <option value="">Padrão do emulador</option>
        <option value="true">Ligada</option>
        <option value="false">Desligada</option>
      </select>
    </Field>
  );
}
