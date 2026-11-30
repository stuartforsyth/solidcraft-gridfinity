# gridfinity/ — the plugin package

What ships, and what `solidcraft-cli plugin check|test` and **Install plugin…**
take. The folder name must equal the manifest's `id`.

```
plugin.json        the manifest: entries, input schemas, commands, limits
gridfinity.wasm    the built component (gitignored — build.sh puts it here)
icons/*.svg        entry icon + a picture per dropdown option
tests/*.json       one case per file, run on the real host (left out of the .zip)
```

Four entries — bin, baseplate, lid, shelf — build, install and ship. See
[../CHANGELOG.md](../CHANGELOG.md).

## Notes that will bite

- `runtime.commands` must list **every** command the plugin calls, by exact id.
  Anything else is `permission_denied`.
- **The 256 host-call limit does not apply here.** It is the default for an
  ordinary entry; `docs/plugins.md` under *Long jobs* gives a job **at least
  1,048,576**, and every entry declares `"job": true`. A bin build makes 220.
  This was briefly believed to be a ceiling and nearly cost the parameters
  table its derived values — see the retraction in HANDOFF.md.
- The other default limits are 10 M fuel / 64 MiB / 5,000 ms guest deadline,
  against host ceilings of 100 G fuel / 128 MiB / 30,000 ms. `plugin.json`
  raises fuel and the deadline; the feature count does not grow with the grid,
  so neither depends on grid size.
- Icon SVGs must pass SolidCraft's own icon lint: `viewBox="0 0 64 64"`,
  absolute `M L C Q A Z` paths, palette role colours only.
- Build for `wasm32-unknown-unknown`, **not** a WASI target, then
  `wasm-tools component new`. A core module or any `wasi:*` import is refused.
