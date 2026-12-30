#!/usr/bin/env python3
"""Make a Sealwax release from the commit tagged v<version> (ADR-021). Three steps, in order:

  python3 tools/release.py build    the Arch package, its signature, a tarball of its files for
                                    the AUR, the package's THIRD-PARTY-LICENSES.txt and their
                                    SHA-256 sums, in .local/release/<version>/
  python3 tools/release.py github   the GitHub release v<version> with those files, the Flatpak's
                                    .flatpakref (tools/flatpak.py site wrote it) and the notes
                                    from CHANGELOG.md
  python3 tools/release.py aur      sealwax-bin's PKGBUILD and .SRCINFO for <version>, committed
                                    and pushed to the AUR

The version is Cargo.toml's. HEAD must be the commit tagged v<version>, the working tree clean,
and CHANGELOG.md must have a "## <version>" section. build runs tools/package-source.py and
makepkg (the Microsoft client ID as package-source.py finds it; without one it stops), in
/var/tmp/sealwax-build, and stops if the package names the builder's home folder. It signs the package with the release key
(the Flatpak repository's, in .local/flatpak/gpg or SEALWAX_FLATPAK_GPG_HOME), whose public half
is packaging/release-key.asc, and stops unless the signature verifies with that file: Update Now
installs nothing else (ADR-021 amendment, 2026-12-18). github checks all that again, and that the
files are the ones build made from the tagged commit. github needs the tag pushed; aur needs the owner's AUR account and SSH key (SEALWAX_AUR_SSH_KEY names the key file
if ssh doesn't find it). Publishing is the owner's act: an agent runs github and aur only on the
owner's word.
"""
import base64
import gzip
import hashlib
import importlib.util
import io
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

root = pathlib.Path(__file__).resolve().parents[1]
AUR_REPO = "ssh://aur@aur.archlinux.org/sealwax-bin.git"
AUR_TEMPLATE = root / "packaging" / "aur" / "sealwax-bin" / "PKGBUILD.in"
STABLE_NAME = "sealwax-x86_64.pkg.tar.zst"
# Update Now downloads the package and this detached signature of it, and installs the package
# only if the signature verifies with RELEASE_KEY (ADR-021 amendment, 2026-12-18).
SIGNATURE_NAME = STABLE_NAME + ".sig"
RELEASE_KEY = root / "packaging" / "release-key.asc"
# The release key is the Flatpak repository's (ADR-027), never committed.
SIGNING_HOME = pathlib.Path(
    os.environ.get("SEALWAX_FLATPAK_GPG_HOME") or root / ".local" / "flatpak" / "gpg"
)
# INSTALL.md's Flatpak command downloads this file through releases/latest, where GitHub counts
# the downloads (ADR-027 amendment), so every release carries it. It is the one tools/flatpak.py
# site wrote for the published repository; it changes only with that repository's address or key.
FLATPAK_REF = root / ".local" / "flatpak" / "site" / "io.github.pixdevsapps.Sealwax.flatpakref"

# makepkg writes the folder it runs in into the package (.BUILDINFO's builddir and startdir), so
# a release is built in this one, which names no one's home.
BUILD_DIR = pathlib.Path("/var/tmp/sealwax-build")
# What a release step commits to a public repository carries the project's name and its no-reply
# address, whatever git's settings and environment say on this computer.
IDENTITY = {
    f"GIT_{role}_{key}": value
    for role in ("AUTHOR", "COMMITTER")
    for key, value in (
        ("NAME", "PixDevsApps"), ("EMAIL", "196759304+PixDevsApps@users.noreply.github.com"),
    )
}
# The commit the files beside it were built from; not uploaded.
COMMIT = "COMMIT"


def run(*args: str, cwd: pathlib.Path = root, env: dict | None = None) -> None:
    subprocess.run(args, cwd=cwd, check=True, env=env)


def output(*args: str, cwd: pathlib.Path = root) -> str:
    return subprocess.check_output(args, cwd=cwd).decode().strip()


def version() -> str:
    return tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]


def release_dir(ver: str) -> pathlib.Path:
    return root / ".local" / "release" / ver


def files(ver: str) -> list[pathlib.Path]:
    out = release_dir(ver)
    return [
        out / f"sealwax-{ver}-1-x86_64.pkg.tar.zst",
        out / STABLE_NAME,
        out / f"sealwax-{ver}-x86_64.tar.gz",
        out / "THIRD-PARTY-LICENSES.txt",
        out / SIGNATURE_NAME,
        out / "SHA256SUMS",
    ]


def notes(ver: str) -> str:
    """CHANGELOG.md's section for `ver`, without its heading."""
    text = (root / "CHANGELOG.md").read_text()
    match = re.search(rf"^## {re.escape(ver)}\b.*?\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not match or not match.group(1).strip():
        raise SystemExit(f'CHANGELOG.md has no "## {ver}" section')
    return match.group(1).strip()


def check_release(ver: str) -> None:
    tag = f"v{ver}"
    if output("git", "status", "--porcelain", "--untracked-files=no"):
        raise SystemExit("the working tree has uncommitted changes")
    tagged = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", f"refs/tags/{tag}^{{commit}}"],
        cwd=root, capture_output=True, text=True,
    ).stdout.strip()
    if tagged != output("git", "rev-parse", "HEAD"):
        raise SystemExit(f"HEAD isn't the commit tagged {tag}")
    notes(ver)


def dearmor(text: str) -> bytes:
    """An ASCII-armored OpenPGP key's bytes: the lines between its headers and its checksum."""
    lines = text.strip().splitlines()
    try:
        body = lines[lines.index("") + 1:]
    except ValueError:
        raise SystemExit(f"{RELEASE_KEY.relative_to(root)} isn't an armored key") from None
    return base64.b64decode("".join(
        line for line in body if not line.startswith(("-----", "="))
    ))


def check_signature(package: pathlib.Path, signature: pathlib.Path) -> None:
    """Stops unless `signature` is a good signature of `package` by RELEASE_KEY, as gpgv checks it
    on the user's computer."""
    if not RELEASE_KEY.exists():
        raise SystemExit(f"{RELEASE_KEY.relative_to(root)} is missing")
    with tempfile.TemporaryDirectory() as tmp:
        keyring = pathlib.Path(tmp) / "release-key.gpg"
        keyring.write_bytes(dearmor(RELEASE_KEY.read_text()))
        home = pathlib.Path(tmp) / "gnupg"
        home.mkdir(mode=0o700)
        ran = subprocess.run(
            ["gpgv", "--homedir", str(home), "--keyring", str(keyring), "--status-fd", "1", "--",
             str(signature), str(package)],
            capture_output=True, env={**os.environ, "LC_ALL": "C"},
        )
    valid = any(line.startswith(b"[GNUPG:] VALIDSIG ") for line in ran.stdout.splitlines())
    if ran.returncode != 0 or not valid:
        raise SystemExit(
            f"{signature.name} doesn't verify with {RELEASE_KEY.relative_to(root)}: "
            "is it the release key's public half?"
        )


def sign(package: pathlib.Path, signature: pathlib.Path) -> None:
    """A detached signature of `package` by the release key, checked as Update Now checks it."""
    if not SIGNING_HOME.exists():
        raise SystemExit(f"no release key in {SIGNING_HOME}: see tools/flatpak.py keygen")
    listed = output("gpg", "--homedir", str(SIGNING_HOME), "--batch", "--with-colons",
                    "--list-secret-keys")
    fingerprint = next(
        (line.split(":")[9] for line in listed.splitlines() if line.startswith("fpr:")), None
    )
    if fingerprint is None:
        raise SystemExit(f"no secret key in {SIGNING_HOME}")
    run("gpg", "--homedir", str(SIGNING_HOME), "--batch", "--yes", "--local-user", fingerprint,
        "--detach-sign", "--output", str(signature), str(package))
    check_signature(package, signature)


def check_built(ver: str) -> None:
    """Stops unless the files are the ones build made from the tagged commit."""
    commit = release_dir(ver) / COMMIT
    built = commit.read_text().strip() if commit.exists() else "an unknown commit"
    head = output("git", "rev-parse", "HEAD")
    if built != head:
        raise SystemExit(f"the files in {release_dir(ver)} are from {built}, not {head}: run build")
    *packed, sums = files(ver)
    wanted = [f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}" for path in packed]
    if sums.read_text().splitlines() != wanted:
        raise SystemExit(f"{sums.name} doesn't match the files: run build")


def remote_tag(tag: str) -> str | None:
    """The commit origin's `tag` names."""
    listed = dict(
        reversed(line.split("\t"))
        for line in output(
            "git", "ls-remote", "--tags", "origin", f"refs/tags/{tag}", f"refs/tags/{tag}^{{}}"
        ).splitlines()
    )
    return listed.get(f"refs/tags/{tag}^{{}}") or listed.get(f"refs/tags/{tag}")


def package_list(text: str, name: str) -> list[str]:
    match = re.search(rf"^{name}=\((.*?)\)", text, re.M | re.S)
    if not match:
        raise SystemExit(f"no {name}=(…) in a PKGBUILD")
    return re.findall(r"'([^']*)'", match.group(1))


def check_paths(package: pathlib.Path) -> None:
    """Stops if a file in the package, or makepkg's own records in it, names the builder's home."""
    home = str(pathlib.Path.home()).encode()
    with tarfile.open(package) as source:
        holding = [
            member.name for member in source
            if home in member.name.encode() or home in member.linkname.encode()
            or (member.isfile() and home in source.extractfile(member).read())
        ]
    if holding:
        raise SystemExit(f"{package.name} names the builder's home folder in {', '.join(holding)}")


def makepkg(ver: str, package_dir: pathlib.Path, *options: str) -> None:
    """Runs makepkg on package_dir's PKGBUILD in BUILD_DIR; the package goes to package_dir."""
    if BUILD_DIR.exists():
        shutil.rmtree(BUILD_DIR)
    # Fails if someone else made the folder in the meantime.
    BUILD_DIR.mkdir(mode=0o700)
    for name in ("PKGBUILD", f"sealwax-{ver}.tar.gz", "THIRD-PARTY-LICENSES.txt"):
        shutil.copy2(package_dir / name, BUILD_DIR)
    folders = {name: str(BUILD_DIR) for name in ("BUILDDIR", "SRCDEST")}
    run("makepkg", *options, cwd=BUILD_DIR,
        env={**os.environ, **folders, "PKGDEST": str(package_dir)})
    shutil.rmtree(BUILD_DIR)


def check_client_id() -> None:
    """Stops if package-source.py finds no Microsoft client ID to build in."""
    spec = importlib.util.spec_from_file_location("package_source", root / "tools" / "package-source.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.release_client_id()


def build(ver: str) -> None:
    check_release(ver)
    check_client_id()
    commit = output("git", "rev-parse", "HEAD")
    run(sys.executable, "tools/package-source.py")
    package_dir = root / ".local" / "package"
    options = ["--cleanbuild", "--force"]
    # Rust from rustup's own installer isn't a pacman package (INSTALL.md).
    if subprocess.run(["pacman", "-T", "rust", "cargo"], capture_output=True).returncode != 0:
        options.append("--nodeps")
    makepkg(ver, package_dir, *options)
    package = package_dir / f"sealwax-{ver}-1-x86_64.pkg.tar.zst"
    check_paths(package)
    out = release_dir(ver)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    named, stable, tarball, licenses, signature, sums = files(ver)
    shutil.copy2(package, named)
    shutil.copy2(package, stable)
    sign(stable, signature)
    shutil.copy2(package_dir / licenses.name, licenses)

    # The package's own files (usr/…) as a plain tarball, for sealwax-bin: owned by root, in
    # name order, with the package's times, so the same package gives the same bytes.
    buffer = io.BytesIO()
    with tarfile.open(package, "r:zst") as source, tarfile.open(
        fileobj=buffer, mode="w", format=tarfile.GNU_FORMAT
    ) as target:
        members = sorted(
            (member for member in source.getmembers() if member.name.startswith("usr")),
            key=lambda member: member.name,
        )
        binary = next((member for member in members if member.name == "usr/bin/sealwax"), None)
        if binary is None:
            raise SystemExit(f"{package.name} has no usr/bin/sealwax")
        # The released binary has no self-test runner or sample mail (ADR-025 amendment): not
        # the runner's option or variable, not the samples' account.
        data = source.extractfile(binary).read()
        for marker in (b"--self-test", b"SEALWAX_SELFTEST_ALLOW_LIVE", b"alex.berg@example.test"):
            if marker in data:
                raise SystemExit(f"{package.name}'s usr/bin/sealwax holds self-test code ({marker.decode()})")
        for member in members:
            member.uid = member.gid = 0
            member.uname = member.gname = "root"
            data = source.extractfile(member) if member.isfile() else None
            target.addfile(member, data)
    with tarball.open("wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as gz:
        gz.write(buffer.getvalue())

    lines = [
        f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}"
        for path in (named, stable, tarball, licenses, signature)
    ]
    sums.write_text("\n".join(lines) + "\n")
    (out / COMMIT).write_text(commit + "\n")
    for path in (named, stable, tarball, licenses, signature, sums):
        print(path)


def github(ver: str) -> None:
    check_release(ver)
    tag = f"v{ver}"
    missing = [path for path in files(ver) if not path.exists()]
    if missing:
        raise SystemExit(f"run build first: {', '.join(path.name for path in missing)} missing")
    # The files may have been changed since build checked them.
    check_built(ver)
    named, stable, _, _, signature, _ = files(ver)
    check_signature(stable, signature)
    check_signature(named, signature)
    for path in files(ver)[:3]:
        check_paths(path)
    if not FLATPAK_REF.exists():
        raise SystemExit(
            f"{FLATPAK_REF.relative_to(root)} is missing: run tools/flatpak.py site first "
            "(INSTALL.md's Flatpak command downloads it from the latest release)"
        )
    pushed = remote_tag(tag)
    if pushed is None:
        raise SystemExit(f"{tag} isn't on origin yet: git push origin {tag}")
    if pushed != output("git", "rev-parse", "HEAD"):
        raise SystemExit(f"origin's {tag} is another commit, {pushed}")
    body = notes(ver) + (
        "\n\n---\n\n**Install, update or uninstall:** see "
        "[INSTALL.md](https://github.com/PixDevsApps/sealwax/blob/main/INSTALL.md), "
        "in plain words.\n"
    )
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as handle:
        handle.write(body)
        notes_file = handle.name
    try:
        run(
            "gh", "release", "create", tag, "--verify-tag", "--title", f"Sealwax {ver}",
            "--notes-file", notes_file, *(str(path) for path in files(ver)), str(FLATPAK_REF),
        )
    finally:
        os.unlink(notes_file)


def aur(ver: str) -> None:
    check_release(ver)
    tarball = files(ver)[2]
    if not tarball.exists():
        raise SystemExit("run build first: the AUR tarball is missing")
    template = AUR_TEMPLATE.read_text()
    source = (root / "packaging" / "PKGBUILD.in").read_text()
    for name in ("depends", "optdepends"):
        if package_list(template, name) != package_list(source, name):
            raise SystemExit(f"{AUR_TEMPLATE.relative_to(root)}'s {name} differs from packaging/PKGBUILD.in's")
    recipe = template.replace("@PKGVER@", ver).replace(
        "@SHA256@", hashlib.sha256(tarball.read_bytes()).hexdigest()
    )
    env = dict(os.environ)
    key = os.environ.get("SEALWAX_AUR_SSH_KEY")
    if key:
        env["GIT_SSH_COMMAND"] = f"ssh -i {key} -o IdentitiesOnly=yes"
    checkout = root / ".local" / "aur" / "sealwax-bin"
    if checkout.exists():
        run("git", "pull", "--ff-only", cwd=checkout, env=env)
    else:
        checkout.parent.mkdir(parents=True, exist_ok=True)
        run("git", "clone", AUR_REPO, str(checkout), env=env)
    (checkout / "PKGBUILD").write_text(recipe)
    # The release's tarball must be what the checksum says, downloaded as an AUR user would.
    run("makepkg", "--verifysource", cwd=checkout)
    (checkout / tarball.name).unlink(missing_ok=True)
    srcinfo = output("makepkg", "--printsrcinfo", cwd=checkout)
    (checkout / ".SRCINFO").write_text(srcinfo + "\n")
    run("git", "add", "PKGBUILD", ".SRCINFO", cwd=checkout)
    run(
        "git", "commit", "--no-gpg-sign", "-m", f"Update to {ver}", cwd=checkout,
        env={**env, **IDENTITY},
    )
    run("git", "push", "origin", "HEAD:master", cwd=checkout, env=env)


def main() -> int:
    steps = {"build": build, "github": github, "aur": aur}
    if len(sys.argv) != 2 or sys.argv[1] not in steps:
        print(__doc__, file=sys.stderr)
        return 2
    steps[sys.argv[1]](version())
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
