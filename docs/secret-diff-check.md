# Credential preflight (before publishing)

Keep live credentials in a local ignored environment file or the authorized
production secret store. Do not paste tokens, private links or passwords into
source, issue/PR text, fixture data, logs or screenshots.

After committing your own reviewed changes locally **before pushing**, with
your local main matching the intended base, run (Bash):

```bash
set -euo pipefail
# Bind actual Git objects for both the commit walk and scanner.
export GIT_NO_REPLACE_OBJECTS=1
base="$(git merge-base main HEAD)"
head="$(git rev-parse HEAD)"
node scripts/check-secret-diff.mjs --base "$base" --head "$head"
# Also check each outgoing commit: a key added and removed within the
# branch could still be exposed through an intermediate commit.
commits="$(git rev-list --reverse --max-count=101 "$base..$head")"
count="$(printf '%s\n' "$commits" | sed '/^$/d' | wc -l | tr -d ' ')"
test "$count" -le 100
while IFS= read -r commit; do
  test -n "$commit" || continue
  parent="$(git rev-parse "$commit^1")"
  node scripts/check-secret-diff.mjs --base "$parent" --head "$commit"
done <<< "$commits"
```

This is a high-confidence credential-file/changed-text check, not a scan of
all past history or arbitrary secrets. It uses exact local Git blobs; no
network lookup or service is contacted, and matches and paths are not printed.
Asset contents are skipped by the file-name suffix list alone: the scanner
does not inspect binary magic or establish that they are genuine media.
Uncommitted changes are also not scanned. Literal registry-scoped npm
`_authToken`, `_auth` and `_password` assignments are checked in changed
`.npmrc` files, but this is not full npm config evaluation or general secret
detection. A blocked result reports a file path SHA-256 and a category
(not the raw key).

The documented public Compose database assignment in the root
`.env.example` has a single exact-line SHA-256 exception. This permits
unrelated edits to that public template while every other assignment and
provider-pattern check still runs. Modified values, other paths, and other
assignments follow the regular checks; no Compose host, username, or
password pattern is trusted by this exception.

The CI check covers owned-repository PR changes and main pushes before the
existing deployment gate, but a public push happens **before** CI can run.
Use the local check for pre-publication prevention. GitHub's repository secret
scanning and push protection, when enabled by the owner, complement it.
Neither this check nor CI success guarantees that every credential was found.
