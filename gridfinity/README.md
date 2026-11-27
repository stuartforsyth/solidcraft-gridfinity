# gridfinity/ — the plugin package

What ships, and what `solidcraft-cli plugin check|test` and **Install plugin…**
take. The folder name must equal the manifest's `id`.

```
plugin.json        the manifest: entries, input schemas, commands, limits
gridfinity.wasm    the built component (gitignored — build.sh puts it here)
icons/*.svg        entry icon + a picture per dropdown option
tests/*.json       one case per file, run on the real host (left out of the .zip)
```

Nothing here yet — Phase 1 of [../PLAN.md](../PLAN.md).

## Notes that will bite

- `runtime.commands` must list **every** command the plugin calls, by exact id.
  Anything else is `permission_denied`.
- Default limits are 10 M fuel / 64 MiB / **256 host calls** / 5,000 ms guest
  deadline. The host's ceilings are 100 G fuel / 128 MiB / 256 host calls /
  30,000 ms. Asking for more host calls than 256 needs the *user* to raise
  **Preferences › Plugins › Max plugin host calls** — so don't.
  The design in PLAN.md §4 keeps it to ~50 regardless of grid size.
- Icon SVGs must pass SolidCraft's own icon lint: `viewBox="0 0 64 64"`,
  absolute `M L C Q A Z` paths, palette role colours only.
- Build for `wasm32-unknown-unknown`, **not** a WASI target, then
  `wasm-tools component new`. A core module or any `wasi:*` import is refused.
