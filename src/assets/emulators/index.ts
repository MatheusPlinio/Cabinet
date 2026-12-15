import azaharCover from "./azahar-cover.svg";
import azaharIcon from "./azahar-icon.svg";
import dolphinCover from "./dolphin-cover.svg";
import dolphinIcon from "./dolphin-icon.svg";
import duckstationCover from "./duckstation-cover.svg";
import duckstationIcon from "./duckstation-icon.svg";
import flycastCover from "./flycast-cover.svg";
import flycastIcon from "./flycast-icon.svg";
import melondsCover from "./melonds-cover.svg";
import melondsIcon from "./melonds-icon.svg";
import mesenCover from "./mesen-cover.svg";
import mesenIcon from "./mesen-icon.svg";
import mgbaCover from "./mgba-cover.svg";
import mgbaIcon from "./mgba-icon.svg";
import pcsx2Cover from "./pcsx2-cover.svg";
import pcsx2Icon from "./pcsx2-icon.svg";
import ppssppCover from "./ppsspp-cover.svg";
import ppssppIcon from "./ppsspp-icon.svg";
import retroarchCover from "./retroarch-cover.svg";
import retroarchIcon from "./retroarch-icon.svg";
import rpcs3Cover from "./rpcs3-cover.svg";
import rpcs3Icon from "./rpcs3-icon.svg";
import ryujinxCover from "./ryujinx-cover.svg";
import ryujinxIcon from "./ryujinx-icon.svg";
import snes9xCover from "./snes9x-cover.svg";
import snes9xIcon from "./snes9x-icon.svg";
import xemuCover from "./xemu-cover.svg";
import xemuIcon from "./xemu-icon.svg";
import xeniaCover from "./xenia-cover.svg";
import xeniaIcon from "./xenia-icon.svg";

export type EmulatorArt = {
  cover: string;
  icon: string;
};

const art: Record<string, EmulatorArt> = {
  pcsx2: { cover: pcsx2Cover, icon: pcsx2Icon },
  duckstation: { cover: duckstationCover, icon: duckstationIcon },
  dolphin: { cover: dolphinCover, icon: dolphinIcon },
  ppsspp: { cover: ppssppCover, icon: ppssppIcon },
  retroarch: { cover: retroarchCover, icon: retroarchIcon },
  melonds: { cover: melondsCover, icon: melondsIcon },
  mgba: { cover: mgbaCover, icon: mgbaIcon },
  flycast: { cover: flycastCover, icon: flycastIcon },
  rpcs3: { cover: rpcs3Cover, icon: rpcs3Icon },
  azahar: { cover: azaharCover, icon: azaharIcon },
  mesen: { cover: mesenCover, icon: mesenIcon },
  snes9x: { cover: snes9xCover, icon: snes9xIcon },
  xemu: { cover: xemuCover, icon: xemuIcon },
  xenia: { cover: xeniaCover, icon: xeniaIcon },
  ryujinx: { cover: ryujinxCover, icon: ryujinxIcon },
};

export function emulatorArt(profileId: string): EmulatorArt | null {
  return art[profileId] ?? null;
}
