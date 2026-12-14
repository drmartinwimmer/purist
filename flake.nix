{
  description = "Fast purist AST linter for enforcing strict Rust code hygiene";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        rustPlatform = pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };
        puristPackage = rustPlatform.buildRustPackage {
          pname = "purist";
          version = "0.3.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
        };
        devShell = pkgs.mkShell {
          buildInputs = with pkgs; [
            toolchain
            cargo-audit
            taplo
            prettier
          ];
        };
      in
      {
        devShells.default = devShell;

        checks = {
          inherit devShell;
          envrc =
            pkgs.runCommand "check-envrc"
              {
                nativeBuildInputs = [
                  pkgs.shellcheck
                  toolchain
                ];
              }
              ''
                shellcheck -s bash ${./.envrc}
                grep -q 'strict_env' ${./.envrc}
                grep -q 'watch_file rust-toolchain.toml' ${./.envrc}
                grep -q 'IN_NIX_SHELL' ${./.envrc}
                rustc --version
                cargo --version
                touch "$out"
              '';
        };

        packages = {
          default = puristPackage;
          purist = puristPackage;
        };

        apps = {
          default = flake-utils.lib.mkApp {
            drv = puristPackage;
          };
          purist = flake-utils.lib.mkApp {
            drv = puristPackage;
          };
        };
      }
    );
}
