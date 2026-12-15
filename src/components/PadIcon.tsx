export function PadIcon({ name }: { name: "dpad" | "a" | "b" | "menu" }) {
  if (name === "dpad") {
    return (
      <svg className="pad-icon pad-dpad" viewBox="0 0 36 18" aria-hidden="true">
        <path d="M8 9H2M2 9l3.2-3.2M2 9l3.2 3.2" />
        <path d="M28 9h6M34 9l-3.2-3.2M34 9l-3.2 3.2" />
        <rect x="14" y="5" width="8" height="8" rx="1.6" />
      </svg>
    );
  }
  if (name === "menu") {
    return (
      <svg className="pad-icon pad-menu" viewBox="0 0 24 24" aria-hidden="true">
        <rect x="3.5" y="5" width="17" height="14" rx="3" />
        <path d="M7.5 9.5h9M7.5 12h9M7.5 14.5h9" />
      </svg>
    );
  }
  return (
    <span className={`pad-icon pad-${name}`} aria-hidden="true">
      {name === "a" ? "A" : "B"}
    </span>
  );
}
