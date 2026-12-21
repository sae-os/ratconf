{
  description = "Ratconf — SaeOS configuration and feature selection";
  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      eachSystem = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ];
      manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
    in
    {
      packages = eachSystem (system: {
        default = nixpkgs.legacyPackages.${system}.rustPlatform.buildRustPackage {
          pname = manifest.package.name;
          inherit (manifest.package) version;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          doCheck = true;
          meta.mainProgram = "ratconf";
        };
      });

      checks = eachSystem (system: {
        package = self.packages.${system}.default;
      });

      devShells = eachSystem (system:
        let pkgs = nixpkgs.legacyPackages.${system};
        in {
          default = pkgs.mkShell {
            packages = with pkgs; [ cargo rustc rustfmt clippy reuse ];
          };
        });
    };
}
