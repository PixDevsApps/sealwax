#!/usr/bin/env python3
"""Tests for what tools/release.py and tools/flatpak.py refuse to publish, in a scratch repository
with stand-ins for the tools that build and upload, and no network: python3 tools/test_release.py"""
import hashlib
import io
import os
import pathlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest

TOOLS = pathlib.Path(__file__).resolve().parent
APP_ID = "io.github.pixdevsapps.Sealwax"
OTHERS = {
    f"GIT_{role}_{key}": f"personal-{role}@example.invalid".lower()
    for role in ("AUTHOR", "COMMITTER") for key in ("NAME", "EMAIL")
}
REAL_GPG = shutil.which("gpg")
NOREPLY = "PixDevsApps <196759304+PixDevsApps@users.noreply.github.com>"
BUILDER = f"""#!/bin/bash
[[ $1 == --version ]] && {{ echo stub; exit; }}
for a in "$@"; do case $a in --repo=*) repo=${{a#--repo=}};; esac; done
b=${{@: -2:1}}
mkdir -p "$repo" "$b"/files/{{bin,share/metainfo,share/applications}}
echo '<release version="9.9.9"' > "$b/files/share/metainfo/{APP_ID}.metainfo.xml"
: > "$b/files/share/applications/{APP_ID}.desktop"
echo "${{BINARY:-a clean binary}}" | tee "$b/files/bin/sealwax" > "$repo/commit"
"""
FLATPAK = """#!/bin/bash
[[ $1 == build-commit-from ]] || exit 0
for a in "$@"; do case $a in --src-repo=*) s=${a#*=};; esac; done
cp "$s/commit" "${@: -2:1}/commit"
"""
GPG = """#!/bin/sh
case "$*" in *--list-secret-keys*) echo "fpr:::::::::ABCD:";; *--export*) echo key;; esac
"""


class Scratch(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.top = pathlib.Path(tmp.name)
        self.repo = self.top / "repo"
        bin_dir, home = self.top / "bin", self.top / "home"
        for folder in (bin_dir, home, self.repo / "tools", self.repo / "packaging" / "flatpak"):
            folder.mkdir(parents=True)
        self.env = {
            **os.environ, "HOME": str(home), "XDG_CONFIG_HOME": str(home / ".config"),
            "GIT_CONFIG_NOSYSTEM": "1", "PATH": f"{bin_dir}:{os.environ['PATH']}",
            "SEALWAX_FLATPAK_URL": "https://flatpak.example.invalid/", "PYTHONDONTWRITEBYTECODE": "1",
            "SEALWAX_MICROSOFT_CLIENT_ID": "00000000-0000-0000-0000-000000000000",
        }
        for name in ("GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "GIT_COMMITTER_NAME",
                     "GIT_COMMITTER_EMAIL", "GIT_DIR", "SEALWAX_FLATPAK_GPG_HOME", "BINARY"):
            self.env.pop(name, None)
        for name, text in {
            "gh": f'#!/bin/sh\necho "$@" >> {self.top}/gh.log\n', "flatpak-builder": BUILDER,
            "flatpak": FLATPAK, "gpg": GPG, "ostree": "#!/bin/sh\n",
            "makepkg": "#!/bin/sh\necho pkgbase = sealwax-bin\n",
            "appstreamcli": "#!/bin/sh\n", "desktop-file-validate": "#!/bin/sh\n",
        }.items():
            (bin_dir / name).write_text(text)
            (bin_dir / name).chmod(0o755)
        self.git("config", "--global", "user.name", "Personal Name", cwd=self.top)
        self.git("config", "--global", "user.email", "personal@example.invalid", cwd=self.top)
        for role in ("author", "committer"):
            self.git("config", "--global", f"{role}.email", "personal@example.invalid", cwd=self.top)
        self.git("config", "--global", "init.defaultBranch", "main", cwd=self.top)
        for bare in ("origin", "pages", "aur"):
            self.git("init", "--quiet", "--bare", str(self.top / f"{bare}.git"), cwd=self.top)

        for name in ("release", "flatpak", "package-source", "flatpak-cargo-sources"):
            shutil.copy(TOOLS / f"{name}.py", self.repo / "tools")
        flatpak = self.repo / "tools" / "flatpak.py"
        text = flatpak.read_text()
        pages = 'PAGES_REPO = "https://github.com/PixDevsApps/sealwax-flatpak.git"'
        self.assertEqual(text.count(pages), 1)
        flatpak.write_text(text.replace(pages, f'PAGES_REPO = "{self.top}/pages.git"'))
        (self.repo / "Cargo.toml").write_text('[workspace.package]\nversion = "9.9.9"\n')
        (self.repo / "Cargo.lock").write_text('[[package]]\nname = "x"\nversion = "1.0.0"\n')
        (self.repo / "CHANGELOG.md").write_text("# Changes\n\n## 9.9.9 — today\n\nNotes.\n")
        (self.repo / ".gitignore").write_text(".local\n")
        (self.repo / "packaging" / "flatpak" / f"{APP_ID}.yml").write_text(
            "build-options:\n  env:\n    CARGO_NET_OFFLINE: 'true'\n"
        )
        self.git("init", "--quiet")
        self.python("flatpak-cargo-sources")
        self.git("add", "--all")
        self.git("commit", "--quiet", "--message", "9.9.9")
        self.git("tag", "v9.9.9")
        self.git("remote", "add", "origin", str(self.top / "origin.git"))
        self.git("push", "--quiet", "origin", "main", "v9.9.9")

    def git(self, *args, cwd=None):
        return subprocess.run(["git", *args], cwd=cwd or self.repo, env=self.env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def python(self, tool, *args, **env):
        ran = subprocess.run([sys.executable, f"tools/{tool}.py", *args], cwd=self.repo,
                             env={**self.env, **env}, capture_output=True, text=True)
        return ran.returncode, ran.stdout + ran.stderr

    def refused(self, why, tool, *args, **env):
        code, said = self.python(tool, *args, **env)
        self.assertNotEqual(code, 0, said)
        self.assertIn(why, said)

    def done(self, tool, *args, **env):
        code, said = self.python(tool, *args, **env)
        self.assertEqual(code, 0, said)

    def only_a_branch(self):
        """v9.9.9 is a branch, and no tag."""
        self.git("tag", "--delete", "v9.9.9")
        self.git("branch", "v9.9.9")

    def move_tag(self):
        self.git("commit", "--quiet", "--allow-empty", "--message", "a fix")
        self.git("tag", "--force", "v9.9.9")


class ClientId(Scratch):
    """No release without the Microsoft client ID that Sign in with Microsoft needs."""

    WHY = "no Microsoft client ID"

    def test_a_package_without_one_is_not_built(self):
        self.refused(self.WHY, "release", "build", SEALWAX_MICROSOFT_CLIENT_ID="")
        self.assertFalse((self.repo / ".local" / "package").exists())

    def test_one_commented_out_in_the_settings_is_none(self):
        settings = pathlib.Path(self.env["XDG_CONFIG_HOME"]) / "sealwax" / "config.toml"
        settings.parent.mkdir(parents=True)
        line = 'client_id = "00000000-0000-0000-0000-000000000000"\n'
        settings.write_text(f"[oauth.microsoft]\n# {line}")
        self.refused(self.WHY, "release", "build", SEALWAX_MICROSOFT_CLIENT_ID="")
        settings.write_text(f"[oauth.microsoft]\n{line}")
        _, said = self.python("release", "build", SEALWAX_MICROSOFT_CLIENT_ID="")
        self.assertNotIn(self.WHY, said)

    def test_a_flatpak_without_one_is_built_only_untagged(self):
        self.refused(self.WHY, "flatpak", "build", SEALWAX_MICROSOFT_CLIENT_ID="")
        self.done("flatpak", "build", "--untagged", SEALWAX_MICROSOFT_CLIENT_ID="")


@unittest.skipUnless(REAL_GPG and shutil.which("gpgv"), "needs gpg and gpgv")
class Packages(Scratch):
    """release.py github."""

    def key(self, user):
        """A throwaway signing key's folder (the real gpg; PATH's is a stand-in)."""
        home = pathlib.Path(tempfile.mkdtemp(prefix="g", dir="/tmp"))
        home.chmod(0o700)
        self.addCleanup(shutil.rmtree, home, True)
        self.addCleanup(subprocess.run, [REAL_GPG.replace("gpg", "gpgconf"), "--homedir", home,
                                         "--kill", "all"], capture_output=True)
        subprocess.run([REAL_GPG, "--homedir", home, "--batch", "--passphrase", "",
                        "--quick-gen-key", user, "future-default", "sign", "never"],
                       check=True, capture_output=True)
        return home

    def built(self, signer=None):
        """The files build leaves, from HEAD: the package signed with the release key, whose
        public half is packaging/release-key.asc, or by `signer`."""
        out = self.repo / ".local" / "release" / "9.9.9"
        out.mkdir(parents=True, exist_ok=True)
        names = ["sealwax-9.9.9-1-x86_64.pkg.tar.zst", "sealwax-x86_64.pkg.tar.zst",
                 "sealwax-9.9.9-x86_64.tar.gz"]
        for name in names[::2]:
            with tarfile.open(out / name, "w:gz") as packed:
                packed.addfile(tarfile.TarInfo("usr/bin/sealwax"), io.BytesIO())
        # The stable name is a copy of the package.
        shutil.copy(out / names[0], out / names[1])
        (out / "THIRD-PARTY-LICENSES.txt").write_text("licences")
        names.append("THIRD-PARTY-LICENSES.txt")
        release = self.key("Release test")
        (self.repo / "packaging" / "release-key.asc").write_bytes(subprocess.run(
            [REAL_GPG, "--homedir", release, "--batch", "--armor", "--export"],
            check=True, capture_output=True,
        ).stdout)
        subprocess.run([REAL_GPG, "--homedir", signer or release, "--batch", "--yes",
                        "--detach-sign", "--output", out / "sealwax-x86_64.pkg.tar.zst.sig",
                        out / "sealwax-x86_64.pkg.tar.zst"], check=True, capture_output=True)
        names.append("sealwax-x86_64.pkg.tar.zst.sig")
        (out / "SHA256SUMS").write_text("".join(
            f"{hashlib.sha256((out / name).read_bytes()).hexdigest()}  {name}\n" for name in names
        ))
        (out / "COMMIT").write_text(self.git("rev-parse", "HEAD") + "\n")
        ref = self.repo / ".local" / "flatpak" / "site" / f"{APP_ID}.flatpakref"
        ref.parent.mkdir(parents=True, exist_ok=True)
        ref.write_text("ref")
        return out

    def uploaded(self):
        log = self.top / "gh.log"
        return log.read_text() if log.exists() else ""

    def test_the_tagged_commits_files_are_uploaded(self):
        self.built()
        self.done("release", "github")
        self.assertIn("release create v9.9.9", self.uploaded())
        self.assertIn("sealwax-x86_64.pkg.tar.zst.sig", self.uploaded())
        self.assertNotIn("COMMIT", self.uploaded())

    def test_a_package_the_release_key_didnt_sign_is_refused(self):
        self.built(signer=self.key("Somebody else"))
        self.refused("doesn't verify with packaging/release-key.asc", "release", "github")
        self.assertEqual(self.uploaded(), "")

    def test_an_annotated_tag_is_followed_to_its_commit(self):
        self.git("tag", "--force", "--annotate", "v9.9.9", "--message", "9.9.9")
        self.git("push", "--quiet", "--force", "origin", "v9.9.9")
        self.built()
        self.done("release", "github")

    def test_a_branch_named_as_the_version_is_no_tag(self):
        self.built()
        self.only_a_branch()
        self.refused("isn't the commit tagged v9.9.9", "release", "github")
        self.assertEqual(self.uploaded(), "")

    def test_the_aur_commit_is_the_projects(self):
        template = self.repo / "packaging" / "aur" / "sealwax-bin" / "PKGBUILD.in"
        template.parent.mkdir(parents=True)
        for recipe in (template, self.repo / "packaging" / "PKGBUILD.in"):
            recipe.write_text("depends=('gtk4')\noptdepends=('gnupg')\npkgver=@PKGVER@\n")
        self.git("add", "--all")
        self.git("commit", "--quiet", "--message", "recipes")
        self.git("tag", "--force", "v9.9.9")
        self.built()
        seed = self.top / "seed"
        self.git("clone", "--quiet", str(self.top / "aur.git"), str(seed), cwd=self.top)
        self.git("commit", "--quiet", "--allow-empty", "--message", "before", cwd=seed)
        self.git("push", "--quiet", "origin", "HEAD:master", cwd=seed)
        checkout = self.repo / ".local" / "aur" / "sealwax-bin"
        checkout.parent.mkdir(parents=True)
        self.git("clone", "--quiet", "--branch", "master", str(self.top / "aur.git"),
                 str(checkout), cwd=self.top)
        self.done("release", "aur", **OTHERS)
        said = self.git("log", "-1", "--format=%s|%an <%ae>|%cn <%ce>", "master",
                        cwd=self.top / "aur.git")
        self.assertEqual(said, f"Update to 9.9.9|{NOREPLY}|{NOREPLY}")

    def test_files_from_another_commit_are_refused(self):
        self.built()
        self.move_tag()
        self.git("push", "--quiet", "--force", "origin", "v9.9.9")
        self.refused("run build", "release", "github")
        self.assertEqual(self.uploaded(), "")

    def test_files_that_dont_say_their_commit_are_refused(self):
        (self.built() / "COMMIT").unlink()
        self.refused("an unknown commit", "release", "github")

    def test_files_that_dont_match_their_sums_are_refused(self):
        (self.built() / "THIRD-PARTY-LICENSES.txt").write_text("changed")
        self.refused("SHA256SUMS doesn't match", "release", "github")

    def test_a_tag_that_is_another_commit_on_origin_is_refused(self):
        self.move_tag()
        self.built()
        self.refused("origin's v9.9.9 is another commit", "release", "github")
        self.assertEqual(self.uploaded(), "")


class Flatpak(Scratch):
    """flatpak.py site and publish."""

    def setUp(self):
        super().setUp()
        (self.repo / ".local" / "flatpak" / "gpg").mkdir(parents=True)

    def test_a_checked_build_is_published_under_the_projects_name(self):
        for step in ("build", "site", "publish"):
            self.done("flatpak", step, **OTHERS)
        pages = self.top / "pages.git"
        self.assertEqual(self.git("log", "--format=%an <%ae>", "main", cwd=pages), NOREPLY)
        self.assertEqual(self.git("log", "--format=%cn <%ce>", "main", cwd=pages), NOREPLY)
        self.assertEqual(self.git("show", "main:repo/commit", cwd=pages), "a clean binary")
        listed = self.git("ls-tree", "-r", "--name-only", "main", cwd=pages)
        self.assertNotIn("site-commit", listed)

    def test_a_build_that_failed_its_checks_is_not_signed(self):
        self.refused("--self-test", "flatpak", "build", BINARY="holds --self-test")
        self.refused("run build first", "flatpak", "site")

    def test_an_untagged_build_is_not_signed(self):
        self.done("flatpak", "build", "--untagged")
        self.refused("run build first", "flatpak", "site")

    def test_a_branch_named_as_the_version_is_no_tag(self):
        self.done("flatpak", "build")
        self.done("flatpak", "site")
        self.only_a_branch()
        self.refused("no tag v9.9.9", "flatpak", "build")
        self.refused("no tag v9.9.9", "flatpak", "site")
        self.refused("no tag v9.9.9", "flatpak", "publish")

    def test_a_site_from_before_the_tag_moved_is_not_published(self):
        self.done("flatpak", "build")
        self.done("flatpak", "site")
        self.move_tag()
        self.refused("run site first", "flatpak", "publish")
        self.refused("run build first", "flatpak", "site")


if __name__ == "__main__":
    unittest.main()
