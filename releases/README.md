# Download the plugin

The built plugin lives here, in git, so downloading it needs no account, no
release page and no build tools. Pick the latest version, install it, done.

## Latest: 0.8.1

**[⬇ Download gridfinity-0.8.1.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.8.1/gridfinity-0.8.1.zip)**  (100 KB)

Then in SolidCraft: **Preferences › Plugins › Install plugin…** and pick the
zip you just downloaded. **Bin**, **Baseplate**, **Lid** and **Shelf** appear
in the menus.

Needs **SolidCraft 0.51.1 or newer**. If yours is older, SolidCraft refuses the
plugin and tells you so — it does not fail obscurely.

**The same file works everywhere.** The plugin is a WebAssembly component that
imports nothing from the operating system: no files, no network, no clock. One
zip covers Linux, macOS and Windows, and on Linux it makes no difference which
distribution you run or how SolidCraft was packaged. There are no per-platform
downloads because there is nothing platform-specific to build.

> **Printed and tested, 2026-12-01.** A shelf off this plugin has been
> printed, fitted with a Skådis T-clip and used — the clip twists in, a bin
> clears it, and the brace holds the deck. Getting there took two prints that
> each found a real fault; both are fixed in 0.8.0. The bin, baseplate and lid
> have not been printed on their own. Please
> [report what did not fit](https://github.com/stuartforsyth/solidcraft-gridfinity/issues).

## Every version

| Version | Date | Download | Needs | What changed |
|---|---|---|---|---|
| **0.8.1** | 2026-12-01 | [zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.8.1/gridfinity-0.8.1.zip) · [notes](0.8.1/RELEASE.md) | SolidCraft ≥ 0.51.1 | **First release confirmed by a printed part.** Same geometry as 0.8.0; adds the Skådis clip author's CC BY credit to what ships |
| 0.8.0 | 2026-12-01 | [zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.8.0/gridfinity-0.8.0.zip) · [notes](0.8.0/RELEASE.md) | SolidCraft ≥ 0.51.1 | **The brace is a flat-bottomed web**: it reaches the middle of the last row without making the shelf any taller |
| 0.7.0 ⚠️ | 2026-12-01 | [notes](0.7.0/RELEASE.md) | — | **Superseded — do not use.** Its brace was a right triangle that forced the plate to grow with it; a 6×6 braced shelf stood 270 mm tall. Fixed in 0.8.0 |
| 0.6.1 | 2026-12-01 | [zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.6.1/gridfinity-0.6.1.zip) · [notes](0.6.1/RELEASE.md) | SolidCraft ≥ 0.51.1 | **Shelf fix found by printing one**: a seated clip fouled the bin, so the deck's cells step clear of it |
| 0.6.0 | 2026-12-01 | [zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.6.0/gridfinity-0.6.0.zip) · [notes](0.6.0/RELEASE.md) | SolidCraft ≥ 0.51.1 | First public build. Bins, baseplates, lids and Skådis wall shelves |

## Checking what you downloaded

Each version's folder carries a `SHA256SUMS`:

```sh
sha256sum -c SHA256SUMS      # macOS: shasum -a 256 -c SHA256SUMS
```

## What is in the zip

```
gridfinity/plugin.json     the manifest: entries, dialogs, limits
gridfinity/gridfinity.wasm the plugin itself, ~100 KB of WebAssembly
gridfinity/README.md       what it is and how to use it
gridfinity/LICENSE         MIT, Stuart Forsyth
```

No installer, no native code, no dependencies. SolidCraft runs the `.wasm` in a
sandbox: it cannot read your files or reach the network, and the manifest lists
every CAD command it is allowed to call.

## Why the builds are committed

Build output is normally ignored here (`dist/`, `gridfinity/*.wasm`), because it
is reproducible from source. These copies are the exception on purpose: **most
people come to download the plugin, not to build it**, and a `.wasm` that is
only in `dist/` on one laptop is not downloadable by anyone. At ~100 KB a
version, keeping them in git costs little and means the download link in this
file never rots.

A release is cut by [`scripts/release.sh`](../scripts/release.sh), which refuses
to write anything until `plugin check` and all 31 `plugin test` cases pass
against the real SolidCraft host — a gate CI cannot run, because SolidCraft is
not available on a runner.
