import os
import platform
import shutil
import subprocess
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent


def _resolve_command(args: list[str]) -> list[str]:
    """Resolve the executable path."""
    exe = shutil.which(args[0])
    if exe is None:
        raise FileNotFoundError(f"Executable not found in PATH: {args[0]}")
    return [exe, *args[1:]]


def _run(args: list[str]) -> int:
    """Execute a command and return its exit code."""
    print(f"Running: {' '.join(args)}", flush=True)
    resolved = _resolve_command(args)
    return subprocess.run(
        args=resolved,
        cwd=REPO_ROOT,
        check=False,
    ).returncode


def _split_env(name: str) -> list[str]:
    raw = os.environ.get(name, "").strip()
    if not raw:
        return []
    return [item for item in raw.replace(",", " ").split() if item]


def _default_targets(system: str) -> list[str | None]:
    # None means the host default target.
    if system == "Windows":
        return [
            "x86_64-pc-windows-msvc",
            "i686-pc-windows-msvc",
            "aarch64-pc-windows-msvc",
        ]
    if system == "Darwin":
        return [
            "x86_64-apple-darwin",
            "aarch64-apple-darwin",
        ]
    if system == "Linux":
        return [
            "x86_64-unknown-linux-gnu",
            "aarch64-unknown-linux-gnu",
        ]
    return [None]


def _default_bundles(system: str) -> str:
    if system == "Windows":
        # Windows installers are NSIS only.
        return "nsis"
    if system == "Darwin":
        return "app,dmg"
    return "appimage,deb,rpm"


def _build_commands() -> list[list[str]]:
    """Return the build commands for the current host platform."""
    system = platform.system()
    targets = _split_env("GITRUK_TARGETS") or _default_targets(system)
    bundles = os.environ.get("GITRUK_BUNDLES", _default_bundles(system)).strip()

    commands: list[list[str]] = []
    for target in targets:
        args = ["npm", "run", "tauri", "build", "--"]
        if target and target.lower() != "default":
            args.extend(["--target", target])
        if bundles:
            args.extend(["--bundles", bundles])
        commands.append(args)
    return commands


def main() -> int:
    for args in _build_commands():
        exit_code = _run(args)
        if exit_code != 0:
            print(f"Command failed with exit code {exit_code}: {' '.join(args)}", flush=True)
            return exit_code
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
