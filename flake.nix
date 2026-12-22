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
    radiance = pkgs.callPackage ./radiance/package.nix {};
  in {
    packages.${system}.radiance = radiance;

    devShells.${system}.default = pkgs.mkShell {
      packages = llama.commands ++ stable-diffusion.commands ++ [
        radiance
        (pkgs.writeShellApplication {
          name = "radiance-server";
          runtimeInputs = [ radiance ];
          text = ''
            exec radiance --config ./radiance/models.yaml "$@"
          '';
        })
        shodan.packages.${system}.default
        (pkgs.writeShellScriptBin "benchmark" ''
          set -euo pipefail

          task="$1"
          provider="$2"
          model="$3"
          setup="$4"

          case "$setup" in
            blender)
              tools="read,ls"
              mcp="blender"
              launcher="blender"
              ;;
            cli)
              tools="bash,read,ls,write,edit"
              mcp=""
              launcher=""
              ;;
            *)
              echo "Unknown Blender setup: $setup" >&2
              exit 2
              ;;
          esac

          root="$(${pkgs.git}/bin/git rev-parse --show-toplevel)"
          task_directory="$root/agent_benchmarks/blender/$task"
          prompt="$(<"$task_directory/prompt.md")"
          timestamp="$(${pkgs.coreutils}/bin/date -u +%y-%m-%d_%H-%M-%S-%3N)"
          result="$root/agent_benchmarks/result/$task-$provider-$model-$setup-$timestamp"

          mkdir -p -- "$root/agent_benchmarks/result"
          mkdir -- "$result"
          cd "$task_directory"

          if [ -n "$launcher" ]; then
            if (echo > /dev/tcp/127.0.0.1/9876) 2>/dev/null; then
              echo "Blender MCP port 9876 is already in use" >&2
              exit 1
            fi

            trap '
              ${pkgs.procps}/bin/pkill -x "blender|\.blender-wrappe" 2>/dev/null || true
              for ((attempt = 0; attempt < 120; attempt++)); do
                ${pkgs.procps}/bin/pgrep -x "blender|\.blender-wrappe" >/dev/null || break
                sleep 0.25
              done
            ' EXIT
            trap 'exit 130' INT
            trap 'exit 143' TERM
            hyprctl eval "hl.exec_cmd('$launcher --factory-startup', { workspace = '10 silent' })"

            deadline=$((SECONDS + 30))
            until (echo > /dev/tcp/127.0.0.1/9876) 2>/dev/null; do
              if (( SECONDS >= deadline )); then
                echo "Blender MCP failed to start" >&2
                exit 1
              fi
              sleep 0.25
            done
          fi

          ${shodan.packages.${system}.default}/bin/shodan \
            --system-prompt blank \
            --provider "$provider" \
            --model "$model" \
            --tools "$tools" \
            --mcp "$mcp" \
            --prompt "$prompt

Input files are in $task_directory. Save the requested files in $result."
        '')

        (pkgs.writeShellScriptBin "benchmark-blender-matrix" ''
          provider="$1"
          model="$2"
          status=0

          for task in level knight-armor sliding-door; do
            for setup in blender cli; do
              printf '\n=== %s / %s ===\n' "$task" "$setup"
              if benchmark "$task" "$provider" "$model" "$setup"; then
                printf 'Completed: %s / %s\n' "$task" "$setup"
              else
                printf 'Failed: %s / %s\n' "$task" "$setup" >&2
                status=1
              fi
            done
          done

          exit "$status"
        '')
      ];

      MODEL = "qwen4-vision";
      SD_MODEL = "Krea2-Turbo";
    };
  };
}
