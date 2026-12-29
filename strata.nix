{ pkgs }:
let
  source = pkgs.fetchFromGitHub {
    owner = "Niko1221";
    repo = "Strata";
    rev = "464a7bde8c67caf98a65a971fa8bc9856720941c";
    hash = "sha256-pVgvqfF5INo0LFcosOcFzNHYH1freP95zX2vzYpogic=";
  };
  cli = pkgs.strata-cli.overrideAttrs {
    version = "0.2.44";
    src = source;
  };
  engine = pkgs.clangStdenv.mkDerivation {
    pname = "strata-glimmer";
    version = "0.1.96";
    src = source;
    cmakeDir = "../engine/src/glimmer";
    nativeBuildInputs = [ pkgs.cmake pkgs.ninja pkgs.rocmPackages.clr pkgs.autoAddDriverRunpath ];
    buildInputs = [ pkgs.rocmPackages.clr pkgs.rocmPackages.rocm-runtime pkgs.rocmPackages.hipblas pkgs.rocmPackages.hipblas-common ];
    CPATH = pkgs.lib.makeSearchPath "include" [ pkgs.rocmPackages.hipblas pkgs.rocmPackages.hipblas-common ];
    cmakeFlags = [
      "-DSTRATA_ENABLE_HIP=ON"
      "-DSTRATA_ENABLE_CUDA=OFF"
      "-DCMAKE_HIP_ARCHITECTURES=gfx1200"
      "-DCMAKE_HIP_COMPILER=${pkgs.rocmPackages.clr.hipClangPath}/clang++"
    ];
    installPhase = ''
      runHook preInstall
      install -Dm755 strata-glimmer "$out/bin/strata-glimmer"
      runHook postInstall
    '';
    meta.mainProgram = "strata-glimmer";
  };
  server = pkgs.writeShellApplication {
    name = "strata-server";
    runtimeInputs = [ cli engine pkgs.jq ];
    text = ''
      model="$PWD/text/models/muse-glimmer-1.5-30b/Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_S.gguf"
      run_directory="''${BENCHMARK_RUN_DIRECTORY:-$PWD/log/strata}"
      mkdir -p "$run_directory"
      draft="$PWD/text/models/muse-glimmer-1.5-30b/dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf"
      projector="$PWD/text/models/muse-glimmer-1.5-30b/mmproj-Muse-Glimmer-1.5-30B-Q8_0.gguf"
      tokenizer="$run_directory/tokenizer"
      profile="$run_directory/strata-profile.json"
      strata-glimmer --export-tokenizer "$model" "$tokenizer"
      jq -n --arg exe "${engine}/bin/strata-glimmer" --arg model "$model" --arg draft "$draft" --arg projector "$projector" --arg tokenizer "$tokenizer" \
        '{exe: $exe, arch: "muse-glimmer", model_name: "muse-glimmer-1.5", tokenizer: $tokenizer, args: ["--model", $model, "--draft", $draft, "--mmproj", $projector, "--vision-mode", "cpu", "--ctx", "200000", "--kv", "q4_0", "--draft-k", "8"]}' > "$profile"
      exec strata serve --profile "$profile" --host 127.0.0.1 --port 18080 --offline
    '';
  };
in { inherit cli engine server; }
