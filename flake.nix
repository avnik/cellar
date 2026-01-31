{
  description = "cellar — CLI launcher for wine prefixes";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
    flake-parts.url = "github:hercules-ci/flake-parts";
  };

  outputs = inputs@{ flake-parts, nixpkgs, crane, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      perSystem = { system, ... }:
        let
          pkgs = import nixpkgs {
            inherit system;
          };

          craneLib = crane.mkLib pkgs;

          src = craneLib.cleanCargoSource ./.;

          commonArgs = {
            inherit src;
            strictDeps = true;

            buildInputs = with pkgs; [
              openssl
            ];

            nativeBuildInputs = with pkgs; [
              pkg-config
            ];
          };

          cellar-unwrapped = craneLib.buildPackage (commonArgs // {
            pname = "cellar";
            version = "0.1.0";
          });
        in {
          packages = {
            inherit cellar-unwrapped;
            default = cellar-unwrapped;
          };

          devShells.default = pkgs.mkShell {
            inputsFrom = [ cellar-unwrapped ];

            packages = with pkgs; [
              rustc
              cargo
              clippy
              rustfmt
            ];

            RUST_BACKTRACE = "1";
          };
        };
    };
}

