{
  pkgs,
  lib,
  winetricks,
  defaultWines ? {
    stable = pkgs.wine;
    staging = pkgs.wineWow64Packages.staging;
    wow64 = pkgs.wineWow64Packages.stable;
  },
  extraWines ? { },
}:

let
  wines = defaultWines // extraWines;

  renderWine = name: wine: {
    inherit name;
    value = {
      wine = "${wine}/bin/wine";
      winetricks = winetricks;
      version = wine.version or null;
    };
  };

  wineAttrs = lib.listToAttrs (lib.mapAttrsToList renderWine wines);

  config = {
    wines = wineAttrs;
    prefixes = { };
  };
in
pkgs.writers.writeTOML "cellar.toml" config
