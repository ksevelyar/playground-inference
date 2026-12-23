{
  pkgs,
  llama-cpp-rocm,
  modelsIni ? ./llama/models.ini,
}: {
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

  ];
}
