#!/usr/bin/env python3
"""Registrar el servidor MCP local después de instalar Helion Notes."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

home = Path.home()
program = home / ".local/bin/helion-notes"
if not program.is_file():
    raise SystemExit("Primero ejecuta instalar.sh")
codex = shutil.which("codex") or "/usr/lib/chatgpt/resources/codex"
if Path(codex).is_file():
    registered = json.loads(subprocess.check_output([codex, "mcp", "list", "--json"]))
    if not any(item["name"] == "helion" for item in registered):
        subprocess.run([codex, "mcp", "add", "helion", "--", str(program), "--mcp"], check=True)
    else:
        print("Codex ya tiene una entrada para Helion. Se conserva.")
folder = Path(os.environ.get("XDG_CONFIG_HOME") or home / ".config") / "Claude"
def register(name,config,extra=None):
    if not config.parent.is_dir():
        print(f"{name} no tiene perfil en este equipo.")
        return
    before = config.read_bytes() if config.exists() else None
    obj = json.loads(before) if before and before.strip() else {}
    servers = obj.setdefault("mcpServers", {})
    if "helion" in servers:
        print(f"{name} ya tiene una entrada para Helion. Se conserva.")
        return
    servers["helion"] = {"command": str(program), "args": ["--mcp"], **(extra or {})}
    if before is not None:
        with tempfile.NamedTemporaryFile(dir=config.parent, prefix=".antes-helion-", delete=False) as backup:
            backup.write(before)
            print(f"Respaldo de {name} en", backup.name)
    with tempfile.NamedTemporaryFile(dir=config.parent, mode="w", delete=False) as updated:
        json.dump(obj, updated, ensure_ascii=False, indent=2)
    if (config.read_bytes() if config.exists() else None) != before:
        os.unlink(updated.name)
        raise SystemExit("La configuración cambió. Vuelve a ejecutar el registro.")
    os.replace(updated.name, config)
    print(f"Reinicia {name} para activar Helion.")


register("Claude Desktop", folder / "claude_desktop_config.json")
register("Cursor",home / ".cursor/mcp.json",{"type":"stdio"})
register("Antigravity",home / ".gemini/config/mcp_config.json")
register("Kiro",home / ".kiro/settings/mcp.json",{"disabled":False,"autoApprove":[]})
