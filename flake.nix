{
  description = "Bounded vector development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = with pkgs; [
          rust-bin.stable.latest.default
          cargo-hack
        ];
      };

      packages.${system}.check = pkgs.writeShellScriptBin "check" ''
        set -e
        cargo hack check --feature-powerset --no-dev-deps
        cargo hack test --each-feature
        cargo fmt --all -- --check --color always
        cargo hack clippy --each-feature
      '';
    };
}
