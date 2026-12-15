const FOCUSABLE = "button, input, select, textarea";

export function focusables(root: ParentNode | null): HTMLElement[] {
  if (!root) return [];
  return [...root.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((element) => {
    if (element.hasAttribute("disabled")) return false;
    if (element.tabIndex < 0) return false;
    return element.getClientRects().length > 0;
  });
}

export function cycleFocus(root: ParentNode | null, direction: -1 | 1) {
  const items = focusables(root);
  if (items.length === 0) return;
  const current = document.activeElement;
  const index = current instanceof HTMLElement ? items.indexOf(current) : -1;
  const start = index === -1 ? (direction > 0 ? -1 : 0) : index;
  items[(start + direction + items.length) % items.length]?.focus();
}

export function activateFocused(root: ParentNode | null) {
  const items = focusables(root);
  const current = document.activeElement;
  const inside = current instanceof HTMLElement && items.includes(current);
  const target = inside ? current : items[0];
  if (!target) return;
  if (!inside) {
    target.focus();
    return;
  }
  if (target instanceof HTMLInputElement && (target.type === "checkbox" || target.type === "radio")) {
    target.click();
    return;
  }
  if (target instanceof HTMLButtonElement) {
    target.click();
    return;
  }
  target.focus();
}

export function stepSelect(direction: -1 | 1): boolean {
  const current = document.activeElement;
  if (!(current instanceof HTMLSelectElement)) return false;
  const count = current.options.length;
  if (count === 0) return true;
  const next = Math.min(count - 1, Math.max(0, current.selectedIndex + direction));
  if (next !== current.selectedIndex) {
    current.selectedIndex = next;
    current.dispatchEvent(new Event("change", { bubbles: true }));
  }
  return true;
}

export function padScope(name: string): HTMLElement | null {
  return document.querySelector<HTMLElement>(`[data-pad-scope="${name}"]`);
}
