{
  pkgs,
  llama-cpp-master-rocm,
  modelsIni ? ./llama/models.ini,
}: let
  promptsDir = "./text/prompts";
  benchDir = "./text/bench";

  readModelFlags = ''
    read_model_flags() {
      local selected_model="$1"
      awk -v selected_model="''${selected_model}" '
        /^\[/ { in_section = ($0 ~ "^\\[" selected_model "\\]$") }
        in_section && /=/ {
          split($0, pair, "=")
          key = pair[1]; sub(/^[ \t]+/, "", key); sub(/[ \t]+$/, "", key)
          value = pair[2]; sub(/^[ \t]+/, "", value); sub(/[ \t]+$/, "", value)
          if (key == "load-on-startup") next
          if (key == "ctx-checkpoints") next
          if (key == "load-mode") next
          print "--" key " " value
        }
      ' ${modelsIni}
    }

    load_model_flags() {
      model_flags=()
      local flag_key flag_value
      while read -r flag_key flag_value; do
        model_flags+=("''${flag_key}" "''${flag_value}")
      done < <(read_model_flags "''${MODEL:?}")
    }
  '';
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
      runtimeInputs = [llama-cpp-master-rocm];
      text = ''
        ${readModelFlags}
        declare -a model_flags=()
        load_model_flags

        PROMPT_NAME="''${1:?}"
        PROMPT_FILE="${promptsDir}/$PROMPT_NAME.md"
        run_timestamp="$(date +%Y-%m-%d_%H-%M-%S)"
        out="${benchDir}/''${MODEL}-''${PROMPT_NAME}-''${run_timestamp}.md"

        mkdir -p "${benchDir}"

        llama-completion \
          "''${model_flags[@]}" \
          --perf \
          --single-turn --no-display-prompt --no-conversation \
          --prompt "$(cat "$PROMPT_FILE")" > "$out"

        echo "Wrote $out"
      '';
    })

    (pkgs.writeShellApplication {
      name = "oneshot";
      runtimeInputs = [llama-cpp-master-rocm];
      text = ''
        PROMPT="''${1:?}"
        llama-completion \
          --models-preset ${modelsIni} \
          --model "''${MODEL:?}" \
          --log-verbosity 0 \
          --single-turn --no-display-prompt --no-conversation \
          --prompt "$PROMPT"
      '';
    })

  ];
}
