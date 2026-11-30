#!/usr/bin/env bash
# What lets the repository take outside contributions safely: the git hooks that format a commit, the files a
# contributor reads, and workflows that give a pull request from a fork no secrets and no release.
set -euo pipefail

root=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$root"
workflows=.github/workflows

fail() {
  echo "FAIL $*" >&2
  exit 1
}

for hook in .githooks/pre-commit .githooks/pre-push; do
  [[ -x $hook ]] || fail "$hook is missing or not executable"
done
grep -q 'core.hooksPath .githooks' flake.nix || fail "the dev shell does not turn the hooks on"

# pre-push checks the commit that is pushed, not the working tree: an unformatted commit whose fix is only in the
# working tree is refused, the commit with the fix passes, and a deletion pushes nothing to check.
hook_repo=$(mktemp -d "${TMPDIR:-/tmp}/liveactivity-hooks.XXXXXX")
trap 'rm -rf "$hook_repo"' EXIT
(
  cd "$hook_repo"
  git init -q -b main
  git config user.name tester
  git config user.email tester@example.com
  mkdir -p .githooks src
  cp "$root/.githooks/pre-push" .githooks/pre-push
  cp "$root/rust-toolchain.toml" .
  printf '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2024"\n' > Cargo.toml
  printf 'pub fn  probe( ) {}\n' > src/lib.rs
  git add -A && git commit -q -m unformatted
  unformatted=$(git rev-parse HEAD)
  printf 'pub fn probe() {}\n' > src/lib.rs
  zero=0000000000000000000000000000000000000000
  if printf 'refs/heads/main %s refs/heads/main %s\n' "$unformatted" "$zero" | .githooks/pre-push 2>/dev/null; then
    fail "pre-push let an unformatted commit through because the working tree was formatted"
  fi
  git commit -q -am formatted
  printf 'refs/heads/main %s refs/heads/main %s\n' "$(git rev-parse HEAD)" "$unformatted" | .githooks/pre-push ||
    fail "pre-push refused a formatted commit"
  printf '(delete) %s refs/heads/old %s\n' "$zero" "$unformatted" | .githooks/pre-push ||
    fail "pre-push refused a deletion"
)

for file in CONTRIBUTING.md CODE_OF_CONDUCT.md SECURITY.md .github/CODEOWNERS .github/dependabot.yml \
  .github/pull_request_template.md .github/ISSUE_TEMPLATE/bug_report.yml .github/ISSUE_TEMPLATE/feature_request.yml \
  .github/ISSUE_TEMPLATE/config.yml; do
  [[ -s $file ]] || fail "$file is missing"
done

# CI runs a pull request's code with a read-only token and no secret.
grep -q 'pull_request_target' "$workflows"/*.yml && fail "a workflow runs pull_request_target"
grep -Eq '^  contents: read$' "$workflows/ci.yml" || fail "ci.yml does not default to contents: read"
grep -q 'secrets\.' "$workflows/ci.yml" && fail "ci.yml reads a secret"

# Releasing runs only in this repository, and auto-release only after CI of a push to main or a manual run.
grep -q "github.repository == '1eedaegon/liveactivity-rs'" "$workflows/auto-release.yml" ||
  fail "auto-release.yml runs outside this repository"
grep -q "github.event.workflow_run.event == 'push'" "$workflows/auto-release.yml" ||
  fail "auto-release.yml does not require a push"
grep -q "github.event.workflow_run.event == 'pull_request'" "$workflows/auto-release.yml" &&
  fail "auto-release.yml follows a pull request's CI"
grep -q "if: github.repository == '1eedaegon/liveactivity-rs'" "$workflows/publish.yml" ||
  fail "publish.yml runs outside this repository"

# Credentials that tools leave beside a checkout stay out of a commit.
for pattern in '*.p8' '*.pem' 'service-account*.json' 'google-services.json' 'GoogleService-Info.plist'; do
  grep -qxF "$pattern" .gitignore || fail ".gitignore does not name $pattern"
done

echo "the repository takes contributions safely"
