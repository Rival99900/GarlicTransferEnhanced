#!/usr/bin/env bash
# Starts the jobs of a run that got no machine again (retry.yml says when).
#   RUN, CHECKS, JOBS, RELEASE: addresses of the GitHub API. ATTEMPT: of the run.
set -euo pipefail

lost=()
broken=0
refused=0
published="$(gh api "$RELEASE" --jq '.assets[].name' 2> /dev/null || true)"
while IFS=$'\t' read -r job machine name; do
  [ -n "$job" ] || continue
  if [ "$machine" = yes ]; then
    echo "$name really failed: it does not start again."
    broken=$((broken + 1))
    continue
  fi
  # GitHub drops this message from the jobs it copies to the next attempt: one
  # job that has it is enough. None has it when somebody stopped the run.
  [[ "$(gh api "$CHECKS/$job/annotations" --jq '.[].message')" != *'was not acquired by Runner'* ]] || refused=1
  if [[ "$name" == build-macos* && "$published" == *.dmg* ]] || [[ "$name" == build-ios* && "$published" == *.ipa* ]]; then
    echo "$name: the release already has its file."
    broken=$((broken + 1))
  else
    lost+=("$job")
  fi
done <<< "$(gh api "$RUN/jobs?per_page=100" --jq '.jobs[] | select(.conclusion == "failure" or .conclusion == "cancelled") | [.id, (if (.runner_name // "") == "" then "no" else "yes" end), .name] | @tsv')"
if [ "$refused" -eq 0 ]; then echo 'No job was waiting for a machine.'; exit 0; fi
if [ "${#lost[@]}" -eq 0 ]; then echo 'No job is waiting for a machine.'; exit 0; fi
if [ "$broken" -eq 0 ]; then
  gh api -X POST "$RUN/rerun-failed-jobs"
else
  gh api -X POST "$JOBS/${lost[ATTEMPT % ${#lost[@]}]}/rerun"
fi
echo "${#lost[@]} job(s) without a machine: asked again."
