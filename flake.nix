{
  description = "cellar — CLI launcher for wine prefixes";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
    flake-parts.url = "github:hercules-ci/flake-parts";
  };

  outputs = inputs@{ flake-parts, nixpkgs, crane, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [ "x86_64-linux" "aarch64-linux" ];

      perSystem = { system, lib, ... }:
        let
          pkgs = import nixpkgs { inherit system; };
          craneLib = crane.mkLib pkgs;

          cellar-unwrapped =
            pkgs.callPackage ./nix/package.nix {
              inherit craneLib;
            };

          cellarConfig =
            pkgs.callPackage ./nix/config.nix {
            };

          cellar =
            pkgs.callPackage ./nix/wrapped.nix {
              inherit cellar-unwrapped cellarConfig;
            };
        in {
          packages = {
            inherit cellar cellar-unwrapped;
            cellar-config = cellarConfig;
            default = cellar;
          };

          devShells.default = pkgs.mkShell {
            inputsFrom = [ cellar-unwrapped ];

            packages = with pkgs; [
              rustc
              cargo
              clippy
              rustfmt
            ];

            CELLAR_CONFIG = cellarConfig;
            RUST_BACKTRACE = "1";
          };
        };
    };
}

