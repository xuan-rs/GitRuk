import json
import sys
import tomlkit
import os

class Paths:
    GITRUK            = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))

    PACKAGE_JSON      = f"{GITRUK}/package.json"
    PACKAGE_LOCK_JSON = f"{GITRUK}/package-lock.json"
    CARGO_TOML        = f"{GITRUK}/src-tauri/Cargo.toml"
    TAURI_CONF_JSON   = f"{GITRUK}/src-tauri/tauri.conf.json"

def read_json(path: str) -> dict:
    with open(path, "r") as f:
        return json.load(f)

def write_json(path: str, data: dict) -> None:
    with open(path, "w") as f:
        json.dump(data, f, indent=2)
        f.write("\n")

def main() -> None:
    version = sys.argv[1]

    package_json      = read_json(Paths.PACKAGE_JSON)
    package_lock_json = read_json(Paths.PACKAGE_LOCK_JSON)
    tauri_conf_json   = read_json(Paths.TAURI_CONF_JSON)
    with open(Paths.CARGO_TOML, "r") as f:
        cargo_toml = tomlkit.parse(f.read())

    package_json["version"] = version
    package_lock_json["version"] = version
    package_lock_json["packages"][""]["version"] = version
    tauri_conf_json["version"] = version
    cargo_toml["package"]["version"] = version

    write_json(Paths.PACKAGE_JSON, package_json)
    write_json(Paths.PACKAGE_LOCK_JSON, package_lock_json)
    write_json(Paths.TAURI_CONF_JSON, tauri_conf_json)
    with open(Paths.CARGO_TOML, "w") as f:
        f.write(tomlkit.dumps(cargo_toml))

if __name__ == "__main__":
    main()
