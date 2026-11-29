"""Where the git-ignored `local/` directory is, from the main checkout or from an agent worktree.

Third-party data that the model's code does not read (scans, the Andreassen 2026 wrist meshes and transforms,
saved archive pages) are kept in `local/research-data/<dataset>/`, outside version control (owner, 2026-11-28),
and only the scripts, their fetch scripts and sha256 manifests are committed. `local/` exists once, in the main
checkout; a worktree under `.claude/worktrees/` shares it. Order: `$KENOMA_LOCAL`, then `<repository>/local`,
then the main checkout's `local/` read from the worktree's `.git` file. Standard library only.
"""
import os

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))


def local_dir():
    """The `local/` directory to read research data from (it may not exist yet)."""
    env = os.environ.get("KENOMA_LOCAL")
    if env:
        return os.path.abspath(env)
    own = os.path.join(ROOT, "local")
    if os.path.isdir(own):
        return own
    dot_git = os.path.join(ROOT, ".git")
    if os.path.isfile(dot_git):
        # A worktree: ".git" holds "gitdir: <main>/.git/worktrees/<name>".
        with open(dot_git) as fh:
            line = fh.read().strip()
        if line.startswith("gitdir:"):
            gitdir = os.path.abspath(os.path.join(ROOT, line[len("gitdir:"):].strip()))
            main = os.path.dirname(os.path.dirname(os.path.dirname(gitdir)))
            if os.path.isdir(os.path.join(main, "local")):
                return os.path.join(main, "local")
    return own


def research_data(dataset):
    """`local/research-data/<dataset>`."""
    return os.path.join(local_dir(), "research-data", dataset)
