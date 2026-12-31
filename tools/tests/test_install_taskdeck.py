"""The universal Linux installer: method choice, checksum gate, per-user install."""

import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "packaging" / "linux" / "install-taskdeck.sh"
APP_ID = "io.github.aufkrawall.Taskman"
ARCHIVE = "taskdeck-v9.9.9-linux-x86_64.tar.gz"


@unittest.skipUnless(shutil.which("bash") and os.name == "posix", "needs POSIX bash")
class Installer(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        self.home = self.dir / "home with space"
        self.home.mkdir()

    def run_script(self, *args, os_release="ID=unknown\n", ostree=False, systemd=True):
        release = self.dir / "os-release"
        release.write_text(os_release)
        marker = self.dir / "ostree"
        if ostree:
            marker.touch()
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(self.home),
            "TASKDECK_OS_RELEASE": str(release),
            "TASKDECK_OSTREE_MARKER": str(marker),
            "TASKDECK_SYSTEMD_DIR": str(self.dir if systemd else self.dir / "none"),
        }
        return subprocess.run(
            ["bash", str(SCRIPT), *args], env=env, capture_output=True, text=True
        )

    def method(self, os_release, **kwargs):
        done = self.run_script("--dry-run", os_release=os_release, **kwargs)
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout.split("method: ")[1].split()[0]

    def test_each_distribution_gets_its_file(self):
        cases = {
            "ID=cachyos\nID_LIKE=arch\n": "arch",
            "ID=ubuntu\nID_LIKE=debian\n": "deb",
            "ID=debian\n": "deb",
            'ID=fedora\n': "rpm",
            'ID="opensuse-tumbleweed"\nID_LIKE="opensuse suse"\n': "rpm",
            "ID=nixos\n": "tar",
            "ID=steamos\nID_LIKE=arch\n": "local",
        }
        for os_release, expected in cases.items():
            with self.subTest(os_release=os_release):
                self.assertEqual(self.method(os_release), expected)

    def test_read_only_or_systemd_less_systems_install_per_user(self):
        fedora = "ID=fedora\n"
        self.assertEqual(self.method(fedora, ostree=True), "local")
        self.assertEqual(self.method("ID=devuan\nID_LIKE=debian\n", systemd=False), "local")

    def release_files(self, digest=None):
        payload = self.dir / "payload"
        (payload / "bin").mkdir(parents=True)
        (payload / "bin" / "taskman").write_text("#!/bin/sh\n")
        for suffix in ("desktop", "svg"):
            shutil.copy2(ROOT / "packaging" / "linux" / f"{APP_ID}.{suffix}", payload)
        files = self.dir / "files"
        files.mkdir()
        archive = files / ARCHIVE
        with tarfile.open(archive, "w:gz") as tar:
            for name in ("bin/taskman", f"{APP_ID}.desktop", f"{APP_ID}.svg"):
                tar.add(payload / name, arcname=name)
        digest = digest or hashlib.sha256(archive.read_bytes()).hexdigest()
        (files / f"{ARCHIVE}.sha256").write_text(f"{digest}  {ARCHIVE}\n")
        return files

    def test_a_per_user_install_can_be_removed_again(self):
        files = self.release_files()
        done = self.run_script("--local", "--from", str(files))
        self.assertEqual(done.returncode, 0, done.stderr)
        binary = self.home / ".local/bin/taskdeck"
        entry = self.home / ".local/share/applications" / f"{APP_ID}.desktop"
        self.assertTrue(os.access(binary, os.X_OK))
        self.assertEqual(os.readlink(binary.with_name("taskman")), "taskdeck")
        self.assertIn(f'Exec="{binary}"\nX-TaskDeck-Installer=local\n', entry.read_text())
        self.assertIn(f"TryExec={binary}\n", entry.read_text())

        done = self.run_script("--uninstall", "--local")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertFalse(binary.exists() or binary.with_name("taskman").is_symlink())
        self.assertFalse(entry.exists())

    def test_a_wrong_checksum_installs_nothing(self):
        files = self.release_files(digest="0" * 64)
        done = self.run_script("--local", "--from", str(files))
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("checksum", done.stderr)
        self.assertFalse((self.home / ".local").exists())

    def test_a_foreign_program_of_that_name_is_left_alone(self):
        files = self.release_files()
        foreign = self.home / ".local/bin/taskman"
        foreign.parent.mkdir(parents=True)
        foreign.write_text("mine")
        done = self.run_script("--local", "--from", str(files))
        self.assertNotEqual(done.returncode, 0)
        self.assertEqual(foreign.read_text(), "mine")


if __name__ == "__main__":
    unittest.main()
