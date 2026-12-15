import type { ReactNode } from "react";

export function Carousel<T>({
  items,
  index,
  step,
  getKey,
  getLabel,
  onSelect,
  onConfirm,
  render,
}: {
  items: T[];
  index: number;
  step: number;
  getKey: (item: T) => string;
  getLabel: (item: T) => string;
  onSelect: (index: number) => void;
  onConfirm: (index: number) => void;
  render: (item: T, place: "center" | "side") => ReactNode;
}) {
  if (items.length === 0) return null;
  const span = Math.min(2, items.length - 1);
  const slots: { delta: number; at: number; item: T }[] = [];
  for (let delta = -span; delta <= span; delta += 1) {
    const at = (index + delta + items.length) % items.length;
    if (slots.some((slot) => slot.at === at)) continue;
    const item = items[at];
    if (!item) continue;
    slots.push({ delta, at, item });
  }

  return (
    <div className="carousel-stage">
      {slots.map((slot) => {
        const distance = Math.abs(slot.delta);
        const scale = distance === 0 ? 1 : distance === 1 ? 0.74 : 0.58;
        const place = distance === 0 ? "center" : "side";
        return (
          <button
            key={getKey(slot.item)}
            type="button"
            className={place === "center" ? "carousel-item center" : "carousel-item side"}
            aria-label={getLabel(slot.item)}
            style={{
              transform: `translate(calc(-50% + ${slot.delta * step}px), -50%) scale(${scale})`,
              opacity: distance === 0 ? 1 : distance === 1 ? 0.78 : 0.42,
              zIndex: 3 - distance,
            }}
            onClick={() => {
              if (slot.delta === 0) onConfirm(slot.at);
              else onSelect(slot.at);
            }}
          >
            {render(slot.item, place)}
          </button>
        );
      })}
    </div>
  );
}
