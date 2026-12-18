#!/usr/bin/env python3
"""Tests for packaging/install-update, the root helper of Update Now (ADR-021 amendment,
2026-12-18): python3 tools/test_install_update.py

A copy of the helper runs as this user, its fixed paths pointed into a scratch folder: stand-ins
for pacman and setpriv on its PATH, a throwaway release key made with the real gpg, and the real
gpgv, vercmp and getent. Nothing is installed and nothing runs as root."""
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
HELPER = ROOT / "packaging" / "install-update"

PACMAN = """#!/bin/bash
# -Qip FILE: the package's name and version, the file's first line ("NAME VERSION").
# -Q NAME: $INSTALLED, or not installed. -U --noconfirm FILE: copies FILE to $LOG.
case $1 in
-Qip) read -r name version < "$2"; printf 'Name            : %s\\nVersion         : %s\\n' "$name" "$version";;
-Q) [[ -n ${INSTALLED:-} ]] || exit 1; echo "$2 $INSTALLED";;
-U) cp -- "$3" "$LOG"; exit "${PACMAN_EXIT:-0}";;
*) exit 9;;
esac
"""

# Drops setpriv's options, records them, and runs the command after --.
SETPRIV = """#!/bin/bash
echo "$*" >> "$SETPRIV_LOG"
while [[ $1 != -- ]]; do shift; done
shift
exec "$@"
"""


def have(*names: str) -> bool:
    return all(shutil.which(name) for name in names)


@unittest.skipUnless(have("gpg", "gpgv", "vercmp", "getent"), "needs gpg, gpgv, vercmp, getent")
class InstallUpdate(unittest.TestCase):
    def setUp(self):
        self.dir = pathlib.Path(tempfile.mkdtemp(prefix="install-update-"))
        self.addCleanup(shutil.rmtree, self.dir)
        bin_dir = self.dir / "bin"
        bin_dir.mkdir()
        for name, body in (("pacman", PACMAN), ("setpriv", SETPRIV)):
            (bin_dir / name).write_text(body)
            (bin_dir / name).chmod(0o755)
        self.work = self.dir / "work"
        self.work.mkdir()
        self.lock = self.dir / "db.lck"
        self.keyring = self.dir / "release-key.gpg"
        self.release = self.key("Sealwax release test")
        self.other = self.key("Somebody else test")
        subprocess.run(
            ["gpg", "--homedir", self.release, "--batch", "--output", self.keyring, "--export"],
            check=True, capture_output=True,
        )
        text = HELPER.read_text()
        for old, new in (
            ("export PATH=/usr/bin", f"export PATH={bin_dir}:/usr/bin"),
            ("[[ $EUID -eq 0 && ", "[[ "),
            ("readonly KEYRING=/usr/share/sealwax/release-key.gpg", f"readonly KEYRING={self.keyring}"),
            ("readonly LOCK=/var/lib/pacman/db.lck", f"readonly LOCK={self.lock}"),
            ("readonly WORK_IN=/var/tmp", f"readonly WORK_IN={self.work}"),
            ("readonly MAX_PACKAGE=$((256 * 1024 * 1024))", "readonly MAX_PACKAGE=4096"),
        ):
            self.assertIn(old, text)
            text = text.replace(old, new)
        self.helper = self.dir / "install-update"
        self.helper.write_text(text)
        self.helper.chmod(0o755)
        self.user = self.dir / "user"
        self.user.mkdir()
        self.log = self.dir / "installed"
        self.setpriv_log = self.dir / "setpriv"

    def key(self, user: str) -> pathlib.Path:
        home = pathlib.Path(tempfile.mkdtemp(prefix="g", dir="/tmp"))
        home.chmod(0o700)
        self.addCleanup(shutil.rmtree, home, True)
        self.addCleanup(
            subprocess.run, ["gpgconf", "--homedir", home, "--kill", "all"], capture_output=True
        )
        subprocess.run(
            ["gpg", "--homedir", home, "--batch", "--passphrase", "", "--quick-gen-key", user,
             "future-default", "sign", "never"],
            check=True, capture_output=True,
        )
        return home

    def package(self, text: str, signer: pathlib.Path | None = None) -> tuple[pathlib.Path, pathlib.Path]:
        package = self.user / "sealwax-x86_64.pkg.tar.zst"
        signature = self.user / "sealwax-x86_64.pkg.tar.zst.sig"
        package.write_text(text)
        signature.unlink(missing_ok=True)
        subprocess.run(
            ["gpg", "--homedir", signer or self.release, "--batch", "--yes", "--detach-sign",
             "--output", signature, package],
            check=True, capture_output=True,
        )
        return package, signature

    def run_helper(self, *arguments, installed="1.9.1-1", pacman_exit=0, uid=True) -> int:
        env = {
            "INSTALLED": installed,
            "PACMAN_EXIT": str(pacman_exit),
            "LOG": str(self.log),
            "SETPRIV_LOG": str(self.setpriv_log),
        }
        if uid:
            env["PKEXEC_UID"] = str(os.getuid())
        result = subprocess.run(
            [str(self.helper), *map(str, arguments)], env=env, capture_output=True,
        )
        self.assertEqual(list(self.work.iterdir()), [], "its folder stays")
        return result.returncode

    def test_installs_a_newer_signed_sealwax(self):
        package, signature = self.package("sealwax 1.10.0-1\n")
        self.assertEqual(self.run_helper(package, signature), 0)
        self.assertEqual(self.log.read_text(), "sealwax 1.10.0-1\n")
        read_as = self.setpriv_log.read_text().splitlines()
        self.assertEqual(len(read_as), 2)
        for line in read_as:
            self.assertIn(f"--reuid={os.getuid()} --regid={os.getgid()} --clear-groups -- head", line)

    def test_refuses_what_the_release_key_didnt_sign(self):
        package, signature = self.package("sealwax 1.10.0-1\n")
        package.write_text("sealwax 1.10.0-1\nsomething else\n")
        self.assertEqual(self.run_helper(package, signature), 4)
        package, signature = self.package("sealwax 1.10.0-1\n", signer=self.other)
        self.assertEqual(self.run_helper(package, signature), 4)
        self.assertFalse(self.log.exists())

    def test_refuses_anything_but_a_newer_sealwax(self):
        package, signature = self.package("sealwax 1.9.1-1\n")
        self.assertEqual(self.run_helper(package, signature), 5, "the same version")
        package, signature = self.package("sealwax 1.8.0-1\n")
        self.assertEqual(self.run_helper(package, signature), 5, "an older one")
        package, signature = self.package("bash 9.0-1\n")
        self.assertEqual(self.run_helper(package, signature), 5, "another package")
        package, signature = self.package("sealwax 1.10.0-1\n")
        self.assertEqual(self.run_helper(package, signature, installed=""), 5, "none installed")
        self.assertFalse(self.log.exists())

    def test_busy_and_failed(self):
        package, signature = self.package("sealwax 1.10.0-1\n")
        self.lock.touch()
        self.assertEqual(self.run_helper(package, signature), 6)
        self.lock.unlink()
        self.assertEqual(self.run_helper(package, signature, pacman_exit=1), 7)

    def test_files_it_cant_read(self):
        package, signature = self.package("sealwax 1.10.0-1\n")
        self.assertEqual(self.run_helper(self.user / "none", signature), 3)
        self.assertEqual(self.run_helper(package, self.user / "none"), 3)
        package.write_text("sealwax 1.10.0-1\n" + "x" * 5000)
        self.assertEqual(self.run_helper(package, signature), 3, "larger than the limit")

    def test_only_as_pkexec_runs_it(self):
        package, signature = self.package("sealwax 1.10.0-1\n")
        self.assertEqual(self.run_helper(package, signature, uid=False), 2)
        self.assertEqual(self.run_helper(package), 2)
        self.assertEqual(self.run_helper(package, signature, signature), 2)
        self.assertFalse(self.log.exists())


if __name__ == "__main__":
    unittest.main()
