"""Crea el APK de OryzaLab para Android.

    python herramientas/crear_apk.py salida.apk [--abi arm64-v8a ...] [--sin-compilar]

Necesita el SDK de Android (build-tools y una plataforma), el NDK, un JDK y los
objetivos de Rust (rustup target add aarch64-linux-android ...). No usa Gradle.

La firma está fuera del repositorio, en ~/.oryzalab (o en ORYZALAB_FIRMA):
    oryzalab.keystore   la clave
    clave.txt           su contraseña
Si se pierde, los teléfonos con la app instalada no podrán actualizarla.
"""
import argparse, os, re, shutil, subprocess, sys, zipfile
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
AND = RAIZ / "android"
OBRA = RAIZ / "target" / "apk"
ABIS = {
    "arm64-v8a": ("aarch64-linux-android", "aarch64-linux-android26-clang"),
    "armeabi-v7a": ("armv7-linux-androideabi", "armv7a-linux-androideabi26-clang"),
    "x86_64": ("x86_64-linux-android", "x86_64-linux-android26-clang"),
}
MIN, OBJETIVO = "26", "35"
WIN = os.name == "nt"


def ultimo(carpeta: Path, patron: str) -> Path:
    def clave(p):
        return [int(x) for x in re.findall(r"\d+", p.name)]
    v = sorted((p for p in carpeta.glob(patron)), key=clave)
    if not v:
        sys.exit(f"No hay nada en {carpeta}/{patron}")
    return v[-1]


def ejecutar(*a, **k):
    subprocess.run([str(x) for x in a], check=True, stdin=subprocess.DEVNULL, **k)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("salida", type=Path)
    ap.add_argument("--abi", action="append", choices=ABIS)
    ap.add_argument("--sin-compilar", action="store_true")
    ar = ap.parse_args()
    abis = ar.abi or ["arm64-v8a", "armeabi-v7a", "x86_64"]

    sdk = Path(os.environ.get("ANDROID_HOME") or Path(os.environ.get("LOCALAPPDATA", "~")) / "Android" / "Sdk").expanduser()
    bt = ultimo(sdk / "build-tools", "3[56].*")
    jar = ultimo(sdk / "platforms", "android-3[56]") / "android.jar"
    ndk = ultimo(sdk / "ndk", "27.*")
    llvm = next((ndk / "toolchains/llvm/prebuilt").iterdir()) / "bin"
    exe, bat, cmd = (".exe", ".bat", ".cmd") if WIN else ("", "", "")
    java = Path(os.environ["JAVA_HOME"]) / "bin" if "JAVA_HOME" in os.environ else None
    javac = java / f"javac{exe}" if java else "javac"

    version = re.search(r'^version = "(\d+)\.(\d+)\.(\d+)"', (RAIZ / "Cargo.toml").read_text("utf8"), re.M).groups()
    codigo = int(version[0]) * 10000 + int(version[1]) * 100 + int(version[2])

    # Biblioteca de Rust. Las rutas del equipo se quitan del binario.
    if not ar.sin_compilar:
        cargo = Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo")
        quitar = [(str(cargo), "cargo"), (str(cargo.resolve()), "cargo"), (str(RAIZ), "oryzalab")]
        sep = "\x1f"
        for abi in abis:
            objetivo, clang = ABIS[abi]
            ent = dict(os.environ)
            var = objetivo.upper().replace("-", "_")
            ent[f"CARGO_TARGET_{var}_LINKER"] = str(llvm / f"{clang}{cmd}")
            # Páginas de 16 KB, que piden los Android nuevos
            ent["CARGO_ENCODED_RUSTFLAGS"] = sep.join([f"--remap-path-prefix={a}={b}" for a, b in quitar] + ["-Clink-arg=-Wl,-z,max-page-size=16384"])
            ejecutar("cargo", "build", "--release", "--manifest-path", AND / "Cargo.toml", "--target", objetivo, "--target-dir", RAIZ / "target" / "android", env=ent, cwd=RAIZ)

    shutil.rmtree(OBRA, ignore_errors=True)
    OBRA.mkdir(parents=True)
    # Recursos y manifiesto
    ejecutar(bt / f"aapt2{exe}", "compile", "--dir", AND / "res", "-o", OBRA / "res.zip")
    ejecutar(bt / f"aapt2{exe}", "link", "-o", OBRA / "base.apk", "-I", jar, "--manifest", AND / "AndroidManifest.xml",
             "--min-sdk-version", MIN, "--target-sdk-version", OBJETIVO, "--version-code", codigo, "--version-name", ".".join(version), OBRA / "res.zip")
    # Java
    (OBRA / "clases").mkdir()
    ejecutar(javac, "-nowarn", "-encoding", "UTF-8", "-source", "11", "-target", "11", "-classpath", jar, "-d", OBRA / "clases", *(AND / "java").rglob("*.java"))
    ejecutar(bt / f"d8{bat}", "--release", "--lib", jar, "--min-api", MIN, "--output", OBRA, *(OBRA / "clases").rglob("*.class"))
    # Todo junto: las bibliotecas van sin comprimir para cargarlas desde el APK
    with zipfile.ZipFile(OBRA / "base.apk", "a") as z:
        z.write(OBRA / "classes.dex", "classes.dex", zipfile.ZIP_DEFLATED)
        for abi in abis:
            z.write(RAIZ / "target/android" / ABIS[abi][0] / "release/liboryzalab.so", f"lib/{abi}/liboryzalab.so", zipfile.ZIP_STORED)
    ejecutar(bt / f"zipalign{exe}", "-f", "-P", "16", "4", OBRA / "base.apk", OBRA / "alineado.apk")

    firma = Path(os.environ.get("ORYZALAB_FIRMA") or Path.home() / ".oryzalab")
    ar.salida.parent.mkdir(parents=True, exist_ok=True)
    ejecutar(bt / f"apksigner{bat}", "sign", "--ks", firma / "oryzalab.keystore", "--ks-pass", f"file:{firma / 'clave.txt'}", "--v4-signing-enabled", "false", "--out", ar.salida, OBRA / "alineado.apk")
    ejecutar(bt / f"apksigner{bat}", "verify", "--min-sdk-version", MIN, ar.salida)
    print(f"{ar.salida}: {ar.salida.stat().st_size / 1e6:.1f} MB, versión {'.'.join(version)} ({codigo}), {', '.join(abis)}")


main()
