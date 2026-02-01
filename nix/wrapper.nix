{
  pkgs,
  lib,
  cellar-unwrapped,
  cellarConfig,
}:

pkgs.runCommand "cellar"
  {
    nativeBuildInputs = [ pkgs.makeWrapper ];
  }
  ''
    mkdir -p $out/bin
    makeShellWrapper ${lib.getExe cellar-unwrapped} $out/bin/cellar \
      --set CELLAR_CONFIG "${cellarConfig}"
  ''
