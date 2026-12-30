#!/usr/bin/env python3
"""Sealwax's Flatpak: build it from the commit tagged v<version>, check it, and make the signed
Flatpak repository people install it from (ADR-027). The steps, in order:

  python3 tools/flatpak.py build    flatpak-builder on `git archive HEAD` with the release manifest
                                    (packaging/flatpak/io.github.pixdevsapps.Sealwax.yml), the
                                    Microsoft client ID as tools/package-source.py finds it; the
                                    result goes into an unsigned repository of its own,
                                    .local/flatpak/release/<version>/repo, and is checked
  python3 tools/flatpak.py site     that commit signed into the published repository,
                                    .local/flatpak/site/repo, with static deltas and the AppStream
                                    data, plus sealwax.flatpakrepo, the app's .flatpakref and an
                                    index.html beside it (tools/release.py github attaches that
                                    .flatpakref to the GitHub release, where INSTALL.md's command
                                    fetches it)
  python3 tools/flatpak.py publish  the site pushed to PixDevsApps/sealwax-flatpak, whose GitHub
                                    Pages serve it: one new commit with no history (the repository
                                    keeps the last commits itself), force-pushed to main
  python3 tools/flatpak.py keygen   the repository's signing key, once, in .local/flatpak/gpg or
                                    SEALWAX_FLATPAK_GPG_HOME (never committed; back it up: a lost
                                    key means everyone adds the repository again)

build needs HEAD to be the commit tagged v<version> and the working tree clean (--untagged builds
HEAD anyway, for a test). site and publish take only a build of the tagged commit that passed its
checks. site needs SEALWAX_FLATPAK_URL, the address the site is served from,
ending in "/". publish publishes: an agent runs it only on the owner's word.
"""
import base64
import hashlib
import importlib.util
import os
import pathlib
import shutil
import subprocess
import sys
import tomllib

root = pathlib.Path(__file__).resolve().parents[1]
APP_ID = "io.github.pixdevsapps.Sealwax"
BRANCH = "stable"
MANIFEST = root / "packaging" / "flatpak" / f"{APP_ID}.yml"
WORK = root / ".local" / "flatpak"
GPG_HOME = pathlib.Path(os.environ.get("SEALWAX_FLATPAK_GPG_HOME") or WORK / "gpg")
SITE = WORK / "site"
KEY_NAME = "Sealwax Flatpak repository"
RUNTIME_REPO = "https://dl.flathub.org/repo/flathub.flatpakrepo"
PAGES_REPO = "https://github.com/PixDevsApps/sealwax-flatpak.git"
# Where the install command fetches the .flatpakref: the latest GitHub release, which counts its
# downloads; GitHub Pages counts nothing (ADR-027 amendment). The site keeps its own copy for
# the command 1.3.0 gave.
RELEASE_REF = f"https://github.com/PixDevsApps/sealwax/releases/latest/download/{APP_ID}.flatpakref"


# The published commit carries the project's name and its no-reply address, whatever git's
# settings and environment say on this computer.
IDENTITY = {
    f"GIT_{role}_{key}": value
    for role in ("AUTHOR", "COMMITTER")
    for key, value in (
        ("NAME", "PixDevsApps"), ("EMAIL", "196759304+PixDevsApps@users.noreply.github.com"),
    )
}
# The commit a checked build, and the signed site, were made from.
COMMIT = "COMMIT"
SITE_COMMIT = WORK / "site-commit"


def run(*args: str, cwd: pathlib.Path = root, env: dict | None = None) -> None:
    print("+", " ".join(args), flush=True)
    subprocess.run(args, cwd=cwd, check=True, env=env)


def output(*args: str, cwd: pathlib.Path = root) -> str:
    return subprocess.check_output(args, cwd=cwd, text=True).strip()


def version() -> str:
    return tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]


def release_dir(ver: str) -> pathlib.Path:
    return WORK / "release" / ver


def tagged_commit(ver: str) -> str:
    """The commit the tag v`ver` names; a branch or anything else of that name isn't it."""
    return output("git", "rev-parse", "--verify", "--quiet", f"refs/tags/v{ver}^{{commit}}")


def check_head(ver: str) -> None:
    if "--untagged" in sys.argv[2:]:
        return
    tag = f"v{ver}"
    if output("git", "status", "--porcelain", "--untracked-files=no"):
        raise SystemExit("the working tree has uncommitted changes")
    try:
        tagged = tagged_commit(ver)
    except subprocess.CalledProcessError:
        raise SystemExit(f"no tag {tag}: tag the version commit first (or --untagged)")
    if tagged != output("git", "rev-parse", "HEAD"):
        raise SystemExit(f"HEAD isn't {tag}")


def check_made(made: pathlib.Path, ver: str, step: str) -> str:
    """The commit tagged v`ver`, if `made` says that `step` ran for it."""
    try:
        tagged = tagged_commit(ver)
    except subprocess.CalledProcessError:
        raise SystemExit(f"no tag v{ver}")
    if not made.exists() or made.read_text().strip() != tagged:
        raise SystemExit(f"run {step} first: there is no checked one of v{ver} ({tagged[:7]})")
    return tagged


def client_id() -> tuple[str, str]:
    """The Microsoft client ID to build in; a release stops without one."""
    spec = importlib.util.spec_from_file_location("package_source", root / "tools" / "package-source.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    if "--untagged" in sys.argv[2:]:
        return module.client_id()
    return module.release_client_id()


def build(ver: str) -> None:
    check_head(ver)
    value, source = client_id()
    commit = output("git", "rev-parse", "HEAD")
    out = release_dir(ver)
    if out.exists():
        shutil.rmtree(out)
    src = out / "src"
    src.mkdir(parents=True)
    archive = subprocess.run(["git", "archive", "--format=tar", "HEAD"], cwd=root, check=True,
                             capture_output=True).stdout
    subprocess.run(["tar", "-x", "-C", str(src)], input=archive, check=True)
    run(sys.executable, "-I", "tools/flatpak-cargo-sources.py", "--check", cwd=src)

    # The client ID goes into a copy of the manifest beside the sources, never into git.
    print(f"Microsoft client ID: {source}")
    manifest = (src / MANIFEST.relative_to(root)).read_text()
    anchor = "    CARGO_NET_OFFLINE: 'true'\n"
    if manifest.count(anchor) != 1:
        raise SystemExit(f"{MANIFEST.name}: build-options.env has no CARGO_NET_OFFLINE line")
    if value:
        manifest = manifest.replace(anchor, anchor + f"    SEALWAX_MICROSOFT_CLIENT_ID: '{value}'\n")
    build_manifest = src / "packaging" / "flatpak" / f"{APP_ID}.build.yml"
    build_manifest.write_text(manifest)

    run(
        "flatpak-builder", "--force-clean",
        f"--state-dir={WORK / 'state'}", f"--default-branch={BRANCH}",
        f"--repo={out / 'repo'}", str(out / "build"), str(build_manifest),
    )
    check(ver)
    if "--untagged" not in sys.argv[2:]:
        (out / COMMIT).write_text(commit + "\n")


def check(ver: str) -> None:
    files = release_dir(ver) / "build" / "files"
    metainfo = files / "share" / "metainfo" / f"{APP_ID}.metainfo.xml"
    desktop = files / "share" / "applications" / f"{APP_ID}.desktop"
    for path in (metainfo, desktop, files / "bin" / "sealwax"):
        if not path.exists():
            raise SystemExit(f"the build has no {path.relative_to(files)}")
    run("appstreamcli", "validate", "--no-net", "--explain", str(metainfo))
    if f'<release version="{ver}"' not in metainfo.read_text():
        raise SystemExit(f"{metainfo.name} has no <release> for {ver}")
    run("desktop-file-validate", str(desktop))
    data = (files / "bin" / "sealwax").read_bytes()
    for marker in (b"--self-test", b"SEALWAX_SELFTEST_ALLOW_LIVE", b"alex.berg@example.test",
                   str(pathlib.Path.home()).encode()):
        if marker in data:
            raise SystemExit(f"/app/bin/sealwax holds {marker.decode()!r}")
    reported = output("flatpak-builder", "--version")
    print(f"checked: {metainfo.name}, {desktop.name}, /app/bin/sealwax ({len(data):,} bytes); {reported}")


def gpg(*args: str) -> str:
    return output("gpg", "--homedir", str(GPG_HOME), "--batch", *args)


def key_id() -> str:
    if not GPG_HOME.exists():
        raise SystemExit("no signing key: python3 tools/flatpak.py keygen")
    for line in gpg("--with-colons", "--list-secret-keys").splitlines():
        fields = line.split(":")
        if fields[0] == "fpr":
            return fields[9]
    raise SystemExit(f"no secret key in {GPG_HOME}")


def keygen() -> None:
    if GPG_HOME.exists() and any(GPG_HOME.iterdir()):
        raise SystemExit(f"{GPG_HOME} already holds a key; remove it by hand to start over")
    GPG_HOME.mkdir(parents=True, exist_ok=True)
    GPG_HOME.chmod(0o700)
    gpg("--passphrase", "", "--quick-gen-key", KEY_NAME, "rsa4096", "sign", "never")
    print(f"signing key {key_id()} in {GPG_HOME}: back the folder up somewhere safe")


def public_key() -> str:
    exported = subprocess.check_output(
        ["gpg", "--homedir", str(GPG_HOME), "--batch", "--export", key_id()]
    )
    return base64.b64encode(exported).decode()


def site(ver: str) -> None:
    url = os.environ.get("SEALWAX_FLATPAK_URL", "")
    if not url.startswith("https://") or not url.endswith("/"):
        raise SystemExit("SEALWAX_FLATPAK_URL must be the site's https:// address, ending in /")
    source = release_dir(ver) / "repo"
    if not source.exists():
        raise SystemExit(f"run build first: {source} is missing")
    tagged = check_made(release_dir(ver) / COMMIT, ver, "build")
    SITE_COMMIT.unlink(missing_ok=True)
    fingerprint = key_id()
    signing = [f"--gpg-sign={fingerprint}", f"--gpg-homedir={GPG_HOME}"]
    repo = SITE / "repo"
    if not repo.exists():
        repo.mkdir(parents=True)
        run("ostree", "init", "--mode=archive-z2", f"--repo={repo}")
    ref = f"app/{APP_ID}/x86_64/{BRANCH}"
    run("flatpak", "build-commit-from", *signing, f"--src-repo={source}", str(repo), ref)
    run(
        "flatpak", "build-update-repo", *signing, "--generate-static-deltas", "--prune",
        "--prune-depth=3", "--title=Sealwax", f"--homepage=https://github.com/PixDevsApps/sealwax",
        f"--default-branch={BRANCH}", str(repo),
    )
    key = public_key()
    (SITE / "sealwax.flatpakrepo").write_text(
        "[Flatpak Repo]\n"
        "Title=Sealwax\n"
        f"Url={url}repo/\n"
        "Homepage=https://github.com/PixDevsApps/sealwax\n"
        "Comment=Sealwax, the email client, from its own repository\n"
        f"DefaultBranch={BRANCH}\n"
        f"GPGKey={key}\n"
    )
    (SITE / f"{APP_ID}.flatpakref").write_text(
        "[Flatpak Ref]\n"
        "Title=Sealwax\n"
        f"Name={APP_ID}\n"
        f"Branch={BRANCH}\n"
        f"Url={url}repo/\n"
        "Homepage=https://pixdevs.com/omarchy/sealwax/\n"
        "SuggestRemoteName=sealwax\n"
        "IsRuntime=false\n"
        f"RuntimeRepo={RUNTIME_REPO}\n"
        f"GPGKey={key}\n"
    )
    (SITE / "index.html").write_text(index_html(url, ver))
    (SITE / ".nojekyll").write_text("")
    digest = hashlib.sha256(key.encode()).hexdigest()[:16]
    SITE_COMMIT.write_text(tagged + "\n")
    print(f"site for {ver} in {SITE}; key {fingerprint} (base64 sha256 {digest}); serve it at {url}")


def index_html(url: str, ver: str) -> str:
    return f"""<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Sealwax Flatpak repository</title>
<style>
  body {{ font: 16px/1.5 system-ui, sans-serif; max-width: 42rem; margin: 2rem auto; padding: 0 1rem; }}
  pre {{ background: #8881; padding: .75rem; overflow-x: auto; }}
</style>
<h1>Sealwax Flatpak repository</h1>
<p>Sealwax {ver}, the email client, as a Flatpak for Linux distributions other than Omarchy and Arch.
On Omarchy, install the Arch package instead: see
<a href="https://github.com/PixDevsApps/sealwax/blob/main/INSTALL.md">INSTALL.md</a>.</p>
<p>Install it, and the GNOME runtime it needs from Flathub, with one line:</p>
<pre>flatpak install --user {RELEASE_REF}</pre>
<p>Updates then come with <code>flatpak update</code>, or from GNOME Software or KDE Discover.
The repository on its own: <a href="sealwax.flatpakrepo">sealwax.flatpakrepo</a>; the file the
line above fetches is <a href="{APP_ID}.flatpakref">here</a> too.</p>
"""


def publish(ver: str) -> None:
    index = SITE / "index.html"
    if not index.exists() or f"Sealwax {ver}," not in index.read_text():
        raise SystemExit(f"run site first: {SITE} isn't {ver}'s")
    check_made(SITE_COMMIT, ver, "site")
    pages = WORK / "pages"
    if pages.exists():
        shutil.rmtree(pages)
    shutil.copytree(SITE, pages)
    run("git", "init", "--quiet", "--initial-branch=main", cwd=pages)
    run("git", "add", "--all", cwd=pages)
    run(
        "git", "commit", "--quiet", "--no-gpg-sign", "--message", f"Sealwax {ver}", cwd=pages,
        env={**os.environ, **IDENTITY},
    )
    run("git", "push", "--force", PAGES_REPO, "main", cwd=pages)


def main() -> int:
    commands = {"build": build, "check": check, "site": site, "publish": publish, "keygen": keygen}
    if len(sys.argv) < 2 or sys.argv[1] not in commands:
        print(__doc__, file=sys.stderr)
        return 2
    command = commands[sys.argv[1]]
    if command is keygen:
        keygen()
    else:
        command(version())
    return 0


if __name__ == "__main__":
    sys.exit(main())
