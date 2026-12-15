export type MenuEntry = {
  id: string;
  label: string;
};

export function ConsoleMenu({
  entries,
  index,
  onHover,
  onChoose,
}: {
  entries: MenuEntry[];
  index: number;
  onHover: (index: number) => void;
  onChoose: (index: number) => void;
}) {
  return (
    <div className="console-menu" role="menu" aria-label="Menu">
      {entries.map((entry, entryIndex) => (
        <button
          key={entry.id}
          type="button"
          role="menuitem"
          className={entryIndex === index ? "menu-item current" : "menu-item"}
          onMouseEnter={() => onHover(entryIndex)}
          onClick={() => onChoose(entryIndex)}
        >
          {entry.label}
        </button>
      ))}
    </div>
  );
}
