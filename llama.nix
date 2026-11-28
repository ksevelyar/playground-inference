{
  pkgs,
  llama-cpp-master-rocm,
  modelsIni ? ./llama/models.ini,
}: let
  promptsDir = "./text/prompts";
  benchDir = "./text/bench";
  serverUrl = "http://127.0.0.1:8080/v1/chat/completions";
in {
  commands = [
    llama-cpp-master-rocm

    (pkgs.writeShellApplication {
      name = "rocm-server";
      runtimeInputs = [llama-cpp-master-rocm];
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
        PROMPT_NAME="''${1:?}"
        PROMPT_FILE="${promptsDir}/$PROMPT_NAME.md"
        run_timestamp="$(date +%Y-%m-%d_%H-%M-%S)"
        out="${benchDir}/''${MODEL}-''${PROMPT_NAME}-''${run_timestamp}.md"

        mkdir -p "${benchDir}"

        jq -n \
          --arg model "$MODEL" \
          --rawfile prompt "$PROMPT_FILE" \
          '{
            model: $model,
            messages: [{role: "user", content: $prompt}],
            temperature: 0.1,
            seed: 42,
            cache_prompt: true,
            reasoning_effort: "low"
          }' > /tmp/benchmark-request.json

        log_lines_before_request="$(wc -l < ./log/router.log 2>/dev/null || echo 0)"

        curl -sS -X POST "${serverUrl}" \
          -H "Content-Type: application/json" \
          -d @/tmp/benchmark-request.json \
          -o /tmp/benchmark-response.json

        {
          jq -r '.choices[0].message.content // .error.message' /tmp/benchmark-response.json
          echo
          echo "## Server timings"
          tail -n "+$((log_lines_before_request + 1))" ./log/router.log \
            | grep -E 'prompt eval time|eval time|prompt eval speed|eval speed|total time|n_gen' \
            || true
        } > "$out"

        echo "Wrote $out"
      '';
    })
  ];
}
