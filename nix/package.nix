{ pkgs, craneLib }:

let
  src = craneLib.cleanCargoSource ../.;
in
craneLib.buildPackage {
  pname = "cellar";
  version = "0.1.0";

  inherit src;
  strictDeps = true;

  buildInputs = with pkgs; [
    openssl
  ];

  nativeBuildInputs = with pkgs; [
    pkg-config
  ];

  meta.mainProgram = "cellar";
}
