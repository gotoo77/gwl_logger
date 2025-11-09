#!/usr/bin/env python3
"""
Menu de développement customisable & interactif (v0.6)
-----------------------------------------------------
✅ Couleurs centralisées via Theme (curses + ANSI)
✅ Navigation fluide ← → ↑ ↓ + raccourcis clavier
✅ Actions cross-platform (Windows/Linux)
✅ PowerShell auto pour RUSTFLAGS sous Windows
✅ i18n intégré (fr/en) depuis devmenu.json (fusionné)
✅ Emojis et couleurs centralisés dans Theme.icons
"""

import curses
import json
import subprocess
import sys
import platform
import re
from pathlib import Path

CONFIG_FILE = "devmenu.json"


# ============================================================
# Chargement config + langue
# ============================================================
def load_config(config_file=CONFIG_FILE):
    """Charge le JSON complet (menus + i18n + projet)."""
    with open(config_file, "r", encoding="utf-8") as f:
        return json.load(f)


# ============================================================
# Thème global : couleurs + emojis
# ============================================================
class Theme:
    def __init__(self):
        self.colors = {
            "title": (2, curses.COLOR_CYAN, -1),
            "success": (1, curses.COLOR_GREEN, -1),
            "warning": (3, curses.COLOR_YELLOW, -1),
            "info": (4, curses.COLOR_MAGENTA, -1),
            "text": (5, curses.COLOR_WHITE, -1),
            "selected": (6, curses.COLOR_BLACK, curses.COLOR_GREEN),
        }

        self.ansi = {
            "reset": "\033[0m",
            "bold": "\033[1m",
            "cyan": "\033[1;36m",
            "blue": "\033[1;34m",
            "magenta": "\033[1;35m",
            "green": "\033[1;32m",
            "yellow": "\033[1;33m",
            "red": "\033[1;31m",
            "gray": "\033[1;30m",
        }

        # 🌈 Table d’icônes centralisée
        self.icons = {
            "success": "✅",
            "failure": "❌",
            "warn": "⚠️",
            "info": "ℹ️",
            "run": "🚀",
            "build": "🔨",
            "check": "🔍",
            "clean": "🧹",
            "exit": "👋",
            "next": "➡️",
            "menu": "📋",
            "doc": "📚",
            "error": "💥",
            "test": "🧪",
            "star": "⭐",
        }

    def setup(self):
        curses.start_color()
        curses.use_default_colors()
        for _, (idx, fg, bg) in self.colors.items():
            curses.init_pair(idx, fg, bg)

    def pair(self, name):
        return curses.color_pair(self.colors[name][0])

    def colorize(self, text, color):
        return f"{self.ansi.get(color, '')}{text}{self.ansi['reset']}"

    def icon(self, name: str) -> str:
        return self.icons.get(name, "")


# ============================================================
# 🌍 Internationalisation
# ============================================================
class I18n:
    def __init__(self, config):
        lang = config.get("project", {}).get("lang", "fr")
        self.translations = config.get("i18n", {}).get(lang, {})
        self.lang = lang

    def t(self, key, **kwargs):
        text = self.translations.get(key, key)
        try:
            return text.format(**kwargs)
        except Exception:
            return text


# ============================================================
# 🧭 Menu principal
# ============================================================
class DevMenu:
    def __init__(self, stdscr):
        self.stdscr = stdscr
        self.theme = Theme()
        self.theme.setup()
        self.config = load_config()
        self.i18n = I18n(self.config)
        curses.curs_set(0)

    # ------------------------------- UI -------------------------------

    def draw_header(self):
        h, w = self.stdscr.getmaxyx()
        title = (
            f"{self.theme.icon('menu')} "
            f"{self.config['project']['icon']} {self.config['project']['name']} - Dev Menu"
        )
        w_safe = w - 1
        self.stdscr.addstr(0, 0, "═" * w_safe, self.theme.pair("title"))
        self.stdscr.addstr(1, 2, title[: w_safe - 4], self.theme.pair("title") | curses.A_BOLD)
        self.stdscr.addstr(2, 0, "═" * w_safe, self.theme.pair("title"))

    def draw_help(self, y):
        self.stdscr.addstr(y, 2, self.i18n.t("HELP")[: curses.COLS - 4], self.theme.pair("title"))

    # ------------------------------- MENUS -------------------------------

    def draw_menu(self, menu_name, selected):
        self.stdscr.erase()
        h, w = self.stdscr.getmaxyx()
        w_safe = w - 1

        if h < 20 or w < 80:
            self.stdscr.addstr(2, 2, self.i18n.t("TOO_SMALL"), self.theme.pair("warning"))
            self.stdscr.refresh()
            curses.napms(1500)
            return

        self.draw_header()
        menu = self.config["menus"][menu_name]
        items = menu["items"]

        self.stdscr.addstr(
            4, 2, self.i18n.t(menu["title"])[: w_safe - 4], self.theme.pair("title") | curses.A_BOLD
        )
        self.draw_help(5)

        y = 7
        for i, item in enumerate(items):
            label = f"[{item['key']}] {item['icon']} {self.i18n.t(item['label'])}"
            if i == selected:
                self.stdscr.addstr(
                    y, 2, "▶ " + label[: w_safe - 6], self.theme.pair("selected") | curses.A_BOLD
                )
            else:
                self.stdscr.addstr(y, 2, "  " + label[: w_safe - 6], self.theme.pair("text"))
            y += 1

        y += 1
        self.stdscr.addstr(y, 0, "─" * w_safe, self.theme.pair("title"))
        y += 1

        item = items[selected]
        # 🔧 Couleurs distinctes selon le type
        if "command" in item:
            self.stdscr.addstr(y, 2, f"{self.theme.icon('build')} Commande:", self.theme.pair("info") | curses.A_BOLD)
            y += 1
            self.stdscr.addstr(y, 5, item["command"][: w_safe - 7], self.theme.pair("info"))
            y += 1
            if "desc" in item:
                self.stdscr.addstr(y, 5, item["desc"][: w_safe - 7], self.theme.pair("text") | curses.A_DIM)
        elif "action" in item:
            self.stdscr.addstr(y, 2, f"{self.theme.icon('run')} Action:", self.theme.pair("success") | curses.A_BOLD)
            y += 1
            self.stdscr.addstr(y, 5, item["action"][: w_safe - 7], self.theme.pair("success"))
            if "desc" in item:
                y += 1
                self.stdscr.addstr(y, 5, item["desc"][: w_safe - 7], self.theme.pair("text") | curses.A_DIM)
        elif "submenu" in item:
            self.stdscr.addstr(y, 2, f"{self.theme.icon('next')} Sous-menu → {item['submenu']}", self.theme.pair("info"))

        self.stdscr.addstr(h - 2, 0, "─" * w_safe, self.theme.pair("title"))
        self.stdscr.refresh()

    def show_menu(self, menu_name):
        menu = self.config["menus"][menu_name]
        items = menu["items"]
        selected = 0

        while True:
            self.draw_menu(menu_name, selected)
            key = self.stdscr.getch()

            if key in (curses.KEY_UP, ord("k")):
                selected = (selected - 1) % len(items)
            elif key in (curses.KEY_DOWN, ord("j")):
                selected = (selected + 1) % len(items)
            elif key in (curses.KEY_LEFT, ord("q")):
                return None
            elif key in (curses.KEY_RIGHT, ord("\n")):
                # ➡️ Flèche droite = Entrée
                return selected
            else:
                try:
                    ch = chr(key).lower()
                except ValueError:
                    ch = ""
                for i, item in enumerate(items):
                    if ch == item["key"].lower():
                        return i

    # ------------------------------- EXECUTION -------------------------------

    def run_command(self, command, description):
        curses.endwin()
        print(self.theme.colorize(f"▶ {description}", "blue"))

        system = platform.system()
        shell = True

        # 💡 Adaptation PowerShell pour RUSTFLAGS
        if "RUSTFLAGS=" in command and system == "Windows":
            match = re.search(r"RUSTFLAGS=['\"]([^'\"]+)['\"]\s*(.*)", command)
            if match:
                flags = match.group(1)
                cmd = match.group(2)
                command = f"$env:RUSTFLAGS='{flags}'; {cmd}"
                shell = ["powershell", "-Command"]
                print(self.theme.colorize(self.i18n.t("PS_ADAPT"), "cyan"))

        # 💡 Adaptation rm → PowerShell (Windows)
        elif system == "Windows" and command.strip().startswith("rm"):
            print(self.theme.colorize("Adaptation Windows → PowerShell (rm→Remove-Item)", "cyan"))

            # Cible le bon dossier de logs (C:\Temp)
            log_path = r"C:\Temp\gwl_*.log"

            # Vérifie que le dossier C:\Temp existe, sinon fallback sur %TEMP%
            if not Path(r"C:\Temp").exists():
                log_path = r"$env:TEMP\gwl_*.log"

            # Commande PowerShell robuste et silencieuse
            ps_cmd = (
                f"if (Test-Path '{log_path}') "
                f"{{ Remove-Item -Path '{log_path}' -ErrorAction SilentlyContinue -Force }} "
                f"else {{ Write-Host 'Aucun fichier à supprimer ({log_path})' }}"
            )

            command = f"powershell -NoProfile -Command \"{ps_cmd}\""


        print(self.theme.colorize(f"$ {command}", "magenta"))

        try:
            if isinstance(shell, list):
                result = subprocess.run(shell + [command])
            else:
                result = subprocess.run(command, shell=True)
        except FileNotFoundError:
            print(self.theme.colorize(f"{self.theme.icon('warn')} {self.i18n.t('POWER_ERR')}", "red"))
            result = subprocess.CompletedProcess(command, returncode=1)

        print("\n" + "=" * 60)
        if result.returncode == 0:
            print(self.theme.colorize(f"{self.theme.icon('success')} {self.i18n.t('SUCCESS')}", "green"))
        else:
            print(self.theme.colorize(f"{self.theme.icon('failure')} {self.i18n.t('FAILURE', code=result.returncode)}", "red"))

        input("\n" + self.i18n.t("PRESS_ENTER"))
        self.stdscr = curses.initscr()
        self.theme.setup()

    # ------------------------------- ACTIONS -------------------------------

    def action_exit(self):
        curses.endwin()
        print(self.theme.colorize(f"\n{self.theme.icon('exit')} {self.i18n.t('QUIT')}\n", "green"))
        sys.exit(0)

    def action_info(self):
        curses.endwin()
        print(self.theme.colorize(f"\n{self.theme.icon('info')} Informations du projet\n", "cyan"))
        proj = self.config.get("project", {})
        print(f"Nom       : {proj.get('name', 'N/A')}")
        print(f"Type      : {proj.get('type', 'N/A')}")
        print(f"Langue    : {proj.get('lang', 'fr')}")
        print(f"Répertoire: {Path.cwd()}")
        subprocess.run("cargo --version", shell=True)
        input("\n" + self.i18n.t("PRESS_ENTER"))
        self.stdscr = curses.initscr()
        self.theme.setup()

    # ------------------------------- NAVIGATION -------------------------------
    def action_run_all_examples(self):
        """Lance tous les fichiers examples/*.rs successivement."""
        curses.endwin()
        examples_dir = Path("examples")
        files = [f.stem for f in examples_dir.glob("*.rs")] if examples_dir.exists() else []

        if not files:
            print(self.theme.colorize(f"{self.theme.icon('warn')} Aucun exemple trouvé dans ./examples/", "red"))
            input("\n" + self.i18n.t("PRESS_ENTER"))
            self.stdscr = curses.initscr()
            self.theme.setup()
            return

        print(self.theme.colorize(f"\n{self.theme.icon('menu')} Lancement de {len(files)} exemples...\n", "cyan"))

        summary = []
        for i, name in enumerate(files, 1):
            cmd = ["cargo", "run", "--example", name]
            header = f"({i}/{len(files)}) {self.theme.icon('run')} Exemple : {name}"
            sep = "=" * len(header)

            print(self.theme.colorize(sep, "gray"))
            print(self.theme.colorize(header, "yellow"))
            print(self.theme.colorize(sep, "gray"))
            print(self.theme.colorize(" ".join(cmd) + "\n", "magenta"))

            try:
                result = subprocess.run(cmd, shell=False)
                summary.append((name, result.returncode))
            except Exception as e:
                print(self.theme.colorize(f"{self.theme.icon('failure')} Erreur : {e}", "red"))
                summary.append((name, 999))
            print()

        print(self.theme.colorize(f"\n{self.theme.icon('info')} Résumé :", "cyan"))
        for name, code in summary:
            icon = self.theme.icon("success") if code == 0 else self.theme.icon("failure")
            color = "green" if code == 0 else "red"
            print(self.theme.colorize(f" {icon} {name}", color))

        print(self.theme.colorize(f"\n{self.theme.icon('success')} Tous les exemples ont été exécutés.\n", "green"))
        input(self.i18n.t("PRESS_ENTER"))
        self.stdscr = curses.initscr()
        self.theme.setup()

    def action_choose_example(self):
        """Permet de choisir un exemple à lancer."""
        self._choose_item("example")
        
    def action_choose_test(self):
        """Permet de choisir un test à lancer."""
        self._choose_item("test")

    def _choose_item(self, kind: str):
        """Sélection interactive générique pour 'example' ou 'test'."""
        folder = Path("examples" if kind == "example" else "tests")
        if not folder.exists():
            curses.endwin()
            print(self.theme.colorize(f"{self.theme.icon('warn')} Aucun dossier {folder}/ trouvé", "red"))
            input("\n" + self.i18n.t("PRESS_ENTER"))
            self.stdscr = curses.initscr()
            self.theme.setup()
            return

        items = [f.stem for f in folder.glob("*.rs")]
        if kind == "test":
            items = [x for x in items if x != "common"]
        if not items:
            curses.endwin()
            print(self.theme.colorize(f"{self.theme.icon('warn')} Aucun {kind} trouvé", "red"))
            input("\n" + self.i18n.t("PRESS_ENTER"))
            self.stdscr = curses.initscr()
            self.theme.setup()
            return

        selected = 0
        while True:
            self.stdscr.erase()
            h, w = self.stdscr.getmaxyx()
            w_safe = w - 1

            self.draw_header()
            title = f"{self.theme.icon('run')} Choisir un {kind}"
            self.stdscr.addstr(4, 2, title[: w_safe - 4], self.theme.pair("title") | curses.A_BOLD)
            self.draw_help(5)

            y = 7
            for i, name in enumerate(items):
                label = f"{self.theme.icon('run')} {name}"
                if i == selected:
                    self.stdscr.addstr(
                        y, 2, f"▶ {label}"[: w_safe - 4], self.theme.pair("selected") | curses.A_BOLD
                    )
                else:
                    self.stdscr.addstr(y, 2, f"  {label}"[: w_safe - 4], self.theme.pair("text"))
                y += 1

            self.stdscr.refresh()
            key = self.stdscr.getch()
            if key in (curses.KEY_UP, ord("k")):
                selected = (selected - 1) % len(items)
            elif key in (curses.KEY_DOWN, ord("j")):
                selected = (selected + 1) % len(items)
            elif key in (curses.KEY_LEFT, ord("q")):
                return
            elif key in (ord("\n"), curses.KEY_RIGHT):
                name = items[selected]
                cmd = f"cargo run --example {name}" if kind == "example" else f"cargo test --test {name} -- --nocapture"
                self.run_command(cmd, f"{kind.capitalize()}: {name}")
                return

    def execute_item(self, menu_name, index):
        item = self.config["menus"][menu_name]["items"][index]
        if "command" in item:
            self.run_command(item["command"], item["label"])
        elif "action" in item:
            method = getattr(self, f"action_{item['action']}", None)
            if callable(method):
                method()
            else:
                curses.endwin()
                print(f"{self.theme.icon('warn')} Action inconnue: {item['action']}")
                input("\nAppuyez sur Entrée...")
                self.stdscr = curses.initscr()
                self.theme.setup()
        elif "submenu" in item:
            self.navigate_menu(item["submenu"])
        return True

    def navigate_menu(self, menu_name):
        if menu_name not in self.config.get("menus", {}):
            curses.endwin()
            print(self.theme.colorize(f"{self.theme.icon('failure')} Menu inconnu : '{menu_name}'", "red"))
            input("\nAppuyez sur Entrée...")
            self.stdscr = curses.initscr()
            self.theme.setup()
            return

        while True:
            choice = self.show_menu(menu_name)
            if choice is None:
                return
            self.execute_item(menu_name, choice)


# ============================================================
# 🚀 Entrée principale
# ============================================================
def main(stdscr):
    DevMenu(stdscr).navigate_menu("main")


if __name__ == "__main__":
    theme = Theme()
    config = load_config()
    i18n = I18n(config)

    try:
        curses.wrapper(main)
        print(theme.colorize(f"\n{theme.icon('exit')} {i18n.t('QUIT')}\n", "green"))
    except KeyboardInterrupt:
        print(theme.colorize(f"\n\n{theme.icon('exit')} {i18n.t('QUIT')}\n", "green"))
    except Exception as e:
        msg = i18n.t("FATAL_ERROR", error=str(e))
        print(theme.colorize(f"\n{theme.icon('failure')} {msg}\n", "red"))
