import { useState } from "react";
import { coverUrl, type Game } from "../api/launcher";

export function CoverFace({ game }: { game: Game }) {
  const [failed, setFailed] = useState(false);
  const src = failed ? null : coverUrl(game.coverPath);
  if (!src) {
    return (
      <span className="game-cover fallback" aria-hidden="true">
        {initials(game.title)}
      </span>
    );
  }
  return <img className="game-cover" src={src} alt="" onError={() => setFailed(true)} />;
}

function initials(title: string): string {
  const letters = title
    .trim()
    .split(/\s+/)
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() ?? "")
    .join("");
  return letters || "?";
}
