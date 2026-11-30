{
  description = "Framework-neutral Live Activity Rust contracts";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-26.05-darwin";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, flake-utils, rust-overlay, ... }:
    flake-utils.lib.eachSystem [
      "x86_64-darwin"
      "aarch64-darwin"
      "x86_64-linux"
      "aarch64-linux"
    ] (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };
        rustToolchain = pkgs.rust-bin.stable."1.96.0".minimal.override {
          extensions = [ "clippy" "llvm-tools-preview" "rust-src" "rustfmt" ];
        };
      in
      {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [ cargo-llvm-cov rustToolchain ];
          shellHook = ''
            # The repository's hooks format a commit and check a push, as CI does; a path set otherwise is kept.
            if [ -d .githooks ] && [ -z "$(git config --local core.hooksPath 2>/dev/null)" ]; then
              git config --local core.hooksPath .githooks
            fi

            echo "liveactivity-rs dev shell: $(rustc --version)"
          '';
        };
      });
}
