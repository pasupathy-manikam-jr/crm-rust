#!/usr/bin/env bash
# Deploys the Release workflow's bundle for a commit (default: origin/main) to the staging box, from this Mac:
# the server downloads the artifact, unpacks it into releases/<sha>, migrates, flips `current`, restarts.
# Rollback: scripts/deploy.sh <older-sha> (it reuses the release if it is still on the server).
set -euo pipefail

HOST=${DEPLOY_HOST:-stagingoriclabde@demo.admin.staging.oriclabdev.com}
APP=crm-rust
PORT=8202
SHA=${1:-$(git rev-parse origin/main)}

ssh "$HOST" "test -d ~/$APP/releases/$SHA" || {
    RUN=$(gh run list --workflow release.yml --commit "$SHA" --status success -L 1 --json databaseId -q '.[0].databaseId')
    [ -n "$RUN" ] || { echo "No successful Release run for $SHA"; exit 1; }
    # The server fetches the artifact from a short-lived signed link, so it needs no GitHub token.
    ARTIFACT=$(gh api "repos/{owner}/{repo}/actions/runs/$RUN/artifacts" -q ".artifacts[] | select(.name == \"$APP-$SHA\") | .id")
    URL=$(curl -fsS -o /dev/null -w '%{redirect_url}' -H "Authorization: Bearer $(gh auth token)" \
        "https://api.github.com/repos/$(gh repo view --json nameWithOwner -q .nameWithOwner)/actions/artifacts/$ARTIFACT/zip")
    ssh "$HOST" "set -e; cd ~/$APP; TMP=\$(mktemp -d); curl -fsS --max-time 300 -o \$TMP/a.zip '$URL'
        unzip -q \$TMP/a.zip -d \$TMP; mkdir -p releases/$SHA; tar -xzf \$TMP/$APP.tar.gz -C releases/$SHA; rm -rf \$TMP
        ln -s ../../.env releases/$SHA/.env; ln -s ../../storage releases/$SHA/storage"
}

ssh "$HOST" "set -e; cd ~/$APP
    (cd releases/$SHA && ./$APP migrate --force)
    ln -sfn releases/$SHA current
    cp current/scripts/watchdog.sh watchdog.sh
    bash watchdog.sh restart
    for i in \$(seq 1 20); do curl -fsS -o /dev/null http://127.0.0.1:$PORT/up && break; sleep 1; done
    curl -fsS -o /dev/null -w 'HTTP %{http_code}\n' http://127.0.0.1:$PORT/$APP/login
    ls -1t releases | tail -n +4 | grep -v $SHA | xargs -r -I{} rm -rf releases/{}"
echo "Deployed $SHA"
