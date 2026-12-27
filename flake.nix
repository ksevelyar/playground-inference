# AMD Radeon RX 9060 XT 16 GB (gfx1200)
# AMD Ryzen 7 7700 (8 cores)
# DDR5 32 GB RAM
{
  description = "llama.cpp + stable-diffusion.cpp";
  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  inputs.shodan.url = "github:ksevelyar/shodan";

  outputs = {
    self,
    nixpkgs,
    shodan,
  }: let
    system = "x86_64-linux";

    pkgs = import nixpkgs {
      inherit system;
      config = {
        allowUnfree = true;
        rocmSupport = true;
      };
    };

    utils = import ./utils.nix { inherit pkgs; };
    llama = import ./llama.nix {
      inherit pkgs;
      llama-cpp-rocm = pkgs.llama-cpp-rocm;
    };
    stable-diffusion = import ./stable-diffusion.nix { inherit pkgs utils; };
    # radiance = pkgs.callPackage ./radiance/package.nix {};
    benchmark = pkgs.rustPlatform.buildRustPackage {
      pname = "benchmark";
      version = "0.1.0";
      src = ./benchmark;
      cargoLock.lockFile = ./benchmark/Cargo.lock;
      TEST_SHELL = pkgs.runtimeShell;
    };
  in {
    packages.${system} = { inherit benchmark; };

    devShells.${system}.default = pkgs.mkShell {
      packages = llama.commands ++ stable-diffusion.commands ++ [
        # radiance
        # (pkgs.writeShellApplication {
        #   name = "radiance-server";
        #   runtimeInputs = [ radiance ];
        #   text = ''
        #     exec radiance --config ./radiance/models.yaml "$@"
        #   '';
        # })
        shodan.packages.${system}.default
        benchmark
      ];

      MODEL = "qwen4-vision";
      SD_MODEL = "Krea2-Turbo";
    };
  };
}
