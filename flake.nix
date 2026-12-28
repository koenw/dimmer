{
  description = "Control the brightness of your screen";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix.url = "github:nix-community/fenix";
    naersk.url = "github:nix-community/naersk";
  };

  outputs = {
    self,
    nixpkgs,
    fenix,
    naersk,
    ...
  }: let
    name = "dimmer";
    supportedSystems = ["x86_64-linux" "aarch64-linux"];
    forAllSystems = nixpkgs.lib.genAttrs supportedSystems;
    nixpkgsFor = forAllSystems (system:
      import nixpkgs {
        inherit system;
        overlays = [self.overlays.${system}];
      });

    checks = forAllSystems (system: nixpkgsFor.${system}.callPackage ./checks.nix {inherit naersk;});
    dimmer = forAllSystems (system: nixpkgsFor.${system}.callPackage ./default.nix {inherit naersk;});
    dimmer-static = forAllSystems (system: nixpkgsFor.${system}.callPackage ./static.nix {inherit fenix naersk;});
  in {
    overlays = forAllSystems (
      system: final: prev: {
        "${name}" = dimmer;
        "${name}-static" = dimmer-static;
      }
    );

    packages = forAllSystems (system: {
      "${name}" = dimmer.${system};
      default = dimmer.${system};
      static = dimmer-static.${system};
    });

    checks = forAllSystems (system: {
      default = checks.${system};
      fmt = nixpkgsFor."${system}".stdenv.mkDerivation {
        name = "${name}-fmt";
        src = ./.;
        doCheck = true;
        nativeBuildInputs = with nixpkgsFor."${system}"; [
          alejandra
          cargo
          rustfmt
        ];
        checkPhase = ''
          alejandra -c .
          cargo fmt --check
        '';
        buildPhase = "touch $out";
      };
    });

    devShells = forAllSystems (system:
      with nixpkgsFor.${system}; {
        default = mkShell {
          nativeBuildInputs = [pkg-config udev.dev];
          buildInputs = [
            alejandra
            pkg-config
            dbus
            libclang
            ddcutil
          ];
          env = {
            "LD_LIBRARY_PATH" = "${lib.makeLibraryPath [dbus ddcutil]}";
            LIBCLANG_PATH = "${lib.makeLibraryPath [pkgs.llvmPackages.libclang.lib]}";
            BINDGEN_EXTRA_CLANG_ARGS = "-I${pkgs.libc.dev}/include";
          };
          shellHook = ''
            user_shell=$(getent passwd "$(whoami)" |cut -d: -f 7)
            exec "$user_shell"
          '';
        };
      });
  };
}
