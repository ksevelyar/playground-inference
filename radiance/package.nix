{
  lib,
  stdenv,
  fetchzip,
  cmake,
  ninja,
  pkg-config,
  ffmpeg,
  rocmPackages,
  autoAddDriverRunpath,
}:

stdenv.mkDerivation {
  pname = "radiance";
  version = "2.12.0";

  src = fetchzip {
    url = "https://codeberg.org/StillDeadcode/radiance/archive/45bdf760b6269c60f172a84ff5cad84107717569.tar.gz";
    hash = "sha256-cYGYV+fm3Y8ZsiPYvXiYhdf9ru4shUJwfwpiM9eNshw=";
  };

  postPatch = ''
    substituteInPlace arch/inkling2/inkling2.cpp \
      --replace-fail 'nm.f(names[s])' 'nm.f("%s", names[s])'
    substituteInPlace arch/qwenimageeditplus/qwenimageeditplus.cpp \
      --replace-fail 'nm.f(suffix)' 'nm.f("%s", suffix)'
  '';

  nativeBuildInputs = [ cmake ninja pkg-config rocmPackages.clr autoAddDriverRunpath ];
  buildInputs = [ ffmpeg rocmPackages.clr rocmPackages.rocm-runtime ];

  cmakeFlags = [
    (lib.cmakeFeature "RAD_WITH_HIP" "ON")
    (lib.cmakeFeature "RAD_GPU_TARGETS" "gfx1200")
    (lib.cmakeFeature "CMAKE_HIP_COMPILER" "${rocmPackages.clr.hipClangPath}/clang++")
    (lib.cmakeFeature "RAD_WITH_FFMPEG" "ON")
    (lib.cmakeBool "RAD_BUILD_TESTS" false)
  ];

  meta = {
    description = "Inference server for AMD GPUs";
    homepage = "https://codeberg.org/StillDeadcode/radiance";
    license = lib.licenses.asl20;
    mainProgram = "radiance";
    platforms = [ "x86_64-linux" ];
  };
}
