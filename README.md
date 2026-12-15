# Daybreak

A survival client mod for [Sunrise](https://playsunrise.net), the Rust rewrite of Minecraft: Java Edition 26.3.
It puts what you need on screen and keeps the rest out of the way.

![The Daybreak menu over a world at dawn](page/menu.jpg)

**Press Right Shift** to open the menu. Type to search, drag anything on your screen to move it, scroll over it to
resize it, and press Ctrl+Z to undo. **B** marks the spot you stand on, holding **C** zooms in, **N** turns on
fullbright and **H** safe light. You can change all of them.

| | |
| --- | --- |
| Coordinates | Position, biome, direction, and the matching Nether position |
| Clock | Your world's time and day |
| Compass | A strip at the top of your screen: which way you look, with your waypoints and last death on it |
| Speed | Frames per second, and ping on servers |
| Armor and tools | Uses left in what you wear and hold, with a warning when low |
| Supplies | How many you have left of what you hold, your arrows and other kit, and free slots |
| Effects | Potion effects and their time left |
| Pickups | What you just picked up, added together |
| Hidden hunger | Saturation above your food, and what the food in your hand would add |
| Waypoints | Spots you marked, with their name and distance when you look at them |
| Last death | Where you died, until you get back there |
| Safe light | Marks on the ground where monsters can appear: red is always, blue is only at night |
| Zoom | Hold a key to look closer, scroll to change how much |
| Fullbright | See in the dark in your own worlds, as if every corner had a torch |
| Low fire | Flames cover less of your view when you burn, or none at all |

Waypoints are kept per world, and per server address. Worlds you join with a friend's invite code share one list, because
the game does not tell mods which one you are in.

Daybreak only runs on your computer. It sends nothing to servers and automates nothing.

## Install

1. In the Sunrise launcher, open **Mods > Installed > Add from source > Repository**.
2. Paste `https://github.com/Strpdslvr/daybreak` and confirm the warning about unreviewed mods.
3. Build when the launcher asks, then play.

You can also choose **Local .smod file** with the file from the [releases](https://gitlab.com/StripedSilver/daybreak/-/releases).

Daybreak is made for Sunrise Nightly 2026-11-20. The launcher says whether it fits another build.

## Develop

`scripts/dev.sh` builds with the Sunrise launcher's own Rust (`sunrise-launcher rust install`) and the
[newest mod tool from main](https://playsunrise.net/docs/modding/start/install-tool); the Nightly's older tool refuses
`page.toml`.

```sh
scripts/dev.sh build              # target/sunrise-mod/daybreak.smod
scripts/dev.sh test               # menu logic, without the game
scripts/dev.sh run --world Test   # a separate game folder under target/
```

| File | What it holds |
| --- | --- |
| `src/features.rs` | Every feature, option and preset, as one table |
| `src/app.rs`, `src/app/view.rs` | The menu: what it does, and how it draws |
| `src/paint.rs`, `src/motion.rs`, `src/sky.rs` | Drawing, mouse, springs, the header's sky |
| `src/doc.rs`, `src/spots.rs` | Saved settings, and the waypoints of each world |
| `src/game.rs`, `src/lib.rs` | The only files that touch Sunrise's API |

`design/` is the interactive mockup the menu was designed in.

The code lives on [GitLab](https://gitlab.com/StripedSilver/daybreak); GitHub holds a mirror, because Sunrise installs mods
from there. Please report problems on GitLab. Licensed under [MIT](LICENSE).

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.