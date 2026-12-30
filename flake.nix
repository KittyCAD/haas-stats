{
  description = "Haas Stats development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    self,
    nixpkgs,
    rust-overlay,
    ...
  }: let
    systems = ["aarch64-darwin" "aarch64-linux" "x86_64-darwin" "x86_64-linux"];
    # Shared App Kit crates must resolve to one tagged Git source.
    kitSources = nixpkgs.lib.unique (
      map (package: package.source or "") (
        builtins.filter
          (package: builtins.elem package.name ["ha-app-ui" "ha-app-kit-ha" "ha-app-kit-runtime"])
          (builtins.fromTOML (builtins.readFile ./Cargo.lock)).package
      )
    );
    cargoLockFile =
      assert nixpkgs.lib.assertMsg (
        builtins.length kitSources <= 1
        && builtins.all
          (source: builtins.match "git[+]https://github[.]com/jessfraz/ha-app-kit[?]tag=v[0-9]+[.][0-9]+[.][0-9]+(-[0-9A-Za-z.-]+)?#[0-9a-f]{40}" source != null)
          kitSources
      ) "App Kit crates must use one tagged release from github.com/jessfraz/ha-app-kit.";
      ./Cargo.lock;
    forAllSystems = nixpkgs.lib.genAttrs systems;
  in {
    packages = forAllSystems (system: let
      pkgs = import nixpkgs {
        inherit system;
        overlays = [(import rust-overlay)];
      };
      toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      rustPlatform = pkgs.makeRustPlatform {
        cargo = toolchain;
        rustc = toolchain;
      };
      cli = rustPlatform.buildRustPackage {
        pname = "haas-stats";
        version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./src
            ./haas-stats/ui
            ./tests
          ];
        };
        cargoLock = {
          lockFile = cargoLockFile;
          allowBuiltinFetchGit = true;
        };
        cargoBuildFlags = ["--bin" "haas-stats"];
        # Check enrollment without connecting to a controller.
        cargoTestFlags = ["--test" "enrollment"];
        nativeBuildInputs = [pkgs.pkg-config];
        buildInputs = [pkgs.aws-lc pkgs.openssl];
        meta = {
          description = "Haas NGC telemetry collector and command-line tools";
          license = pkgs.lib.licenses.mit;
          mainProgram = "haas-stats";
          platforms = systems;
        };
      };
    in {
      haas-stats = cli;
      default = cli;
    });
    apps = forAllSystems (system: let
      app = {
        type = "app";
        meta.description = "Haas NGC telemetry collector and command-line tools";
        program = "${self.packages.${system}.haas-stats}/bin/haas-stats";
      };
    in {
      haas-stats = app;
      default = app;
    });
    devShells = forAllSystems (system: let
      pkgs = import nixpkgs {
        inherit system;
        overlays = [(import rust-overlay)];
      };
    in {
      default = pkgs.mkShell {
        packages = with pkgs; [
          (rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
          python314
          uv
          cmake
          pkg-config
          openssl
          cargo-nextest
          cargo-sort
          toml-cli
          jq
          just
          actionlint
          shellcheck
          cargo-deny
        ];
      };
    });
  };
}
