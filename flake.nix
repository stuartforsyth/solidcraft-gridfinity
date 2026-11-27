# flake.nix — the devShell for this project, entered automatically by direnv.
#
# What goes where, per ~/nixos-dotfiles/docs/direnv-and-devshells.md §3:
#   system-wide (capability/devtools.nix) : tools you run by hand anywhere —
#                                           rustup, clang, pkg-config, direnv
#   here                                  : tools ONLY this project needs
#
# So the Rust toolchain is deliberately NOT in this shell: rustup owns it, and
# the wasm32 target has to be added through rustup in any case. The shellHook
# checks for it once rather than letting cargo fail later with a confusing
# "can't find crate for `std`".
{
  description = "Gridfinity generator for SolidCraft — a WebAssembly plugin";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05"; # same as the fleet

  outputs =
    { nixpkgs, ... }:
    let
      # The fleet's own template is single-system. This repo is public, so it
      # covers the usual four instead — three extra lines, and a clone on a Mac
      # still gets a working shell.
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAll = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forAll (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              # Wraps the built core module as a WebAssembly component. SolidCraft
              # refuses a plain module, so nothing builds without this, and no
              # other package provides it.
              wasm-tools

              # build.sh zips the package with shutil.make_archive — there is no
              # `zip` on this machine, and Python is one dependency fewer to argue
              # about than adding one.
              python3
            ];

            shellHook = ''
              if command -v rustup >/dev/null 2>&1; then
                rustup target list --installed 2>/dev/null \
                  | grep -qx wasm32-unknown-unknown \
                  || echo "gridfinity: missing target — run  rustup target add wasm32-unknown-unknown"
              else
                echo "gridfinity: rustup not found. NixOS: it is in nixos-dotfiles capability/devtools.nix."
              fi
            '';
          };
        }
      );
    };
}
