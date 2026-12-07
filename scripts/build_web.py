"""Build the Patachon web (wasm32 + WebGL2) app into target/web.

Requirements: the wasm32-unknown-unknown Rust target, wasm-bindgen-cli matching the
wasm-bindgen version in Cargo.lock, and a Dear ImGui provider module built by the
dear-imgui-rs xtask (see docs/web.md). Pass that directory with --provider.
"""

import argparse
import hashlib
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROVIDER_FILES = ["imgui-sys-v1.js", "imgui-sys-v1.wasm", "imgui-sys-v1-wrapper.js"]
# Must match the provider: its globals start at 64 MiB of the shared 256 MiB memory.
LINK_ARGS = [
    "--import-memory",
    "--export-memory",
    "--initial-memory=67108864",
    "--max-memory=268435456",
    "--import-table",
    "--growable-table",
    "--table-base=4096",
]


def run(*command: str) -> None:
    print("+", " ".join(command), flush=True)
    subprocess.run(command, cwd=ROOT, check=True)


def wasm_bindgen_version() -> str:
    lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    match = re.search(r'name = "wasm-bindgen"\nversion = "([^"]+)"', lock)
    if not match:
        sys.exit("wasm-bindgen is missing from Cargo.lock")
    return match.group(1)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--provider", type=Path, required=True, help="Dear ImGui provider directory")
    parser.add_argument("--out", type=Path, default=ROOT / "target" / "web")
    parser.add_argument("--profile", default="release")
    args = parser.parse_args()

    expected = wasm_bindgen_version()
    installed = subprocess.run(["wasm-bindgen", "--version"], capture_output=True, text=True, check=True)
    if expected not in installed.stdout:
        sys.exit(f"wasm-bindgen-cli {expected} required, found {installed.stdout.strip()}")

    command = ["cargo", "rustc", "--locked", "-p", "patachon", "--bin", "patachon"]
    command += ["--target", "wasm32-unknown-unknown", "--profile", args.profile, "--"]
    for arg in LINK_ARGS:
        command += ["-C", f"link-arg={arg}"]
    run(*command)

    profile_dir = "debug" if args.profile == "dev" else args.profile
    wasm = ROOT / "target" / "wasm32-unknown-unknown" / profile_dir / "patachon.wasm"
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    for stale in out.iterdir():
        shutil.rmtree(stale) if stale.is_dir() else stale.unlink()
    run("wasm-bindgen", "--target", "web", "--no-typescript", "--out-name", "patachon",
        "--out-dir", str(out), str(wasm))
    for name in PROVIDER_FILES:
        shutil.copy2(args.provider / name, out / name)

    # Version every asset URL with a content hash so browsers fetch new builds instead of
    # reusing cached copies (GitHub Pages serves them with max-age=600).
    digest = hashlib.sha256()
    for path in sorted(out.iterdir()):
        digest.update(path.name.encode())
        digest.update(path.read_bytes())
    version = digest.hexdigest()[:12]
    wrapper = out / "imgui-sys-v1-wrapper.js"
    wrapper.write_text(
        wrapper.read_text(encoding="utf-8").replace(
            "'./imgui-sys-v1.js'", f"'./imgui-sys-v1.js?v={version}'"),
        encoding="utf-8")
    wasm_bytes = sum(path.stat().st_size for path in out.glob("*.wasm"))
    page = (ROOT / "web" / "index.html").read_text(encoding="utf-8")
    page = page.replace("%PATACHON_VERSION%", version).replace("%WASM_BYTES%", str(wasm_bytes))
    (out / "index.html").write_text(page, encoding="utf-8")
    print(f"Web app written to {out}")


if __name__ == "__main__":
    main()