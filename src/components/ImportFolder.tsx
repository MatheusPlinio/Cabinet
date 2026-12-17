import { useState, type FormEvent } from "react";
import type { Emulator } from "../api/launcher";
import { Field, Modal } from "./Field";

export function ImportFolder({
  emulators,
  onClose,
  onChoose,
}: {
  emulators: Emulator[];
  onClose: () => void;
  onChoose: (emulatorId: string) => void;
}) {
  const ordered = emulators.slice().sort((a, b) => a.name.localeCompare(b.name, "pt-BR"));
  const [choice, setChoice] = useState(ordered[0]?.id ?? "");

  function submit(event: FormEvent) {
    event.preventDefault();
    if (choice) onChoose(choice);
  }

  return (
    <Modal title="Importar pasta" onClose={onClose}>
      <form onSubmit={submit} className="form">
        <Field label="Emulador">
          <select value={choice} onChange={(event) => setChoice(event.target.value)} autoFocus>
            {ordered.map((item) => (
              <option key={item.id} value={item.id}>
                {item.name}
              </option>
            ))}
          </select>
        </Field>
        <div className="form-actions">
          <button type="button" className="ghost" onClick={onClose}>
            Cancelar
          </button>
          <button type="submit" className="primary" disabled={!choice}>
            Escolher pasta
          </button>
        </div>
      </form>
    </Modal>
  );
}
