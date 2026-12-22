{
  pkgs,
  llama-cpp-rocm,
  modelsIni ? ./llama/models.ini,
}: let
  promptsDir = "./text/prompts";
  benchDir = "./text/bench";
in {
  commands = [
    llama-cpp-rocm

    (pkgs.writeShellApplication {
      name = "rocm-server";
      runtimeInputs = [llama-cpp-rocm];
      text = ''
        mkdir -p ./log
        exec llama-server \
          --models-preset ${modelsIni} \
          --models-max 1 \
          --host 0.0.0.0 \
          --port 8080 \
          --parallel 1 \
          --log-file "./log/router.log"
      '';
    })

    (pkgs.writeShellApplication {
      name = "benchmark-prompt";
      runtimeInputs = [pkgs.curl pkgs.jq];
      text = ''
        MODEL="''${MODEL:?}"
        PROMPT_NAME="''${1:?Usage: benchmark-prompt PROMPT [llama|radiance]}"
        server="''${2:-llama}"
        case "$server" in
          llama) port=8080 ;;
          radiance) port=8000 ;;
          *) echo "Unknown server: $server (use llama or radiance)" >&2; exit 2 ;;
        esac

        prompt_file="${promptsDir}/$PROMPT_NAME.md"
        run_timestamp="$(date +%Y-%m-%d_%H-%M-%S)"
        out="${benchDir}/''${server}-''${MODEL}-''${PROMPT_NAME}-''${run_timestamp}.md"
        response="$(mktemp)"
        trap 'rm -f "$response"' EXIT

        mkdir -p "${benchDir}"
        jq -n \
          --arg model "$MODEL" \
          --rawfile prompt "$prompt_file" \
          '{
            model: $model,
            messages: [{role: "user", content: $prompt}],
            temperature: 0.1,
            seed: 42,
            cache_prompt: true,
            reasoning_effort: "low"
          }' | curl -fsS "http://127.0.0.1:$port/v1/chat/completions" \
            -H "Content-Type: application/json" \
            -d @- -o "$response"

        {
          jq -r '.choices[0].message.content // .error.message // ""' "$response"
          echo
          echo "## Server timings"
          jq '.timings // {}' "$response"
          echo
          echo "## Token usage"
          jq '.usage // {}' "$response"
        } > "$out"

        echo "Wrote $out"
      '';
    })
  ];
}
