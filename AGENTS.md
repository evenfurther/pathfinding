# Pathfinding release procedure

Use the repository's `./release.sh` for releases. Run it only when publication
is authorized: it passes `--execute` to `cargo release` and is not a dry run.

1. Start on a clean, attached Git `main` branch at the intended upstream
   commit. Verify the release version, CI, Git signing, crates.io credentials,
   and GitHub permissions to push and create releases. Don't bump versions
   manually; the script and Cargo release configuration do that.
2. Preview the generated changelog without writing to the working tree:

   ```sh
   nix shell nixpkgs#git-extras -c git-changelog -n -x
   ```

3. Set `GIT_EDITOR` for this invocation. For an interactive minor release:

   ```sh
   GIT_EDITOR=vim ./release.sh minor
   ```

   The editor receives `CHANGELOG.md` after generation and before the
   changelog commit. Edit only the new section. Keep its `n.n.n / YYYY-MM-DD`
   heading, underline, and indented bullets: `cargo release` replaces
   `n.n.n` with the tag, and `release.sh` extracts the indented lines for
   the GitHub release notes. Leave prior releases intact.

   In a noninteractive session, use
   `GIT_EDITOR=/absolute/path/to/changelog-editor ./release.sh minor`.
   Prepare and test that executable on a scratch copy first. It must take the
   changelog path as its argument, preserve the heading and previous releases,
   and exit nonzero if it cannot apply the intended edit. Use
   `GIT_EDITOR=true` only if the generated notes have been reviewed and
   should be kept verbatim. Keep the Cargo confirmation prompt enabled unless
   unattended publication was explicitly authorized.
4. Verify the expected version on crates.io, the signed tag on the upstream
   repository, and the GitHub release for that exact tag. If any step fails,
   inspect the local commits and tag and check both remotes before retrying:
   a failed invocation can leave a partially published release.
