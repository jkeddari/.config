#!/bin/zsh
set -e

# WezTerm sorted active workspace names and wrapped at both ends. Zellij also
# lists exited sessions; exclude those so a navigation key won't resurrect one.
sessions=()
while IFS= read -r line; do
    [[ $line == *' (EXITED - attach to resurrect)' ]] && continue
    [[ $line == *' [Created '* ]] || continue
    sessions+=("${line% \[Created *}")
done <<< "$(zellij list-sessions --no-formatting)"

current=$ZELLIJ_SESSION_NAME

if (( ${#sessions} < 2 )); then
    exit 0
fi
sessions=("${(@f)$(printf '%s\n' "${sessions[@]}" | LC_ALL=C sort)}")

for ((index = 1; index <= ${#sessions}; index++)); do
    if [[ ${sessions[index]} == "$current" ]]; then
        if [[ $1 == previous ]]; then
            index=$(( (index - 2 + ${#sessions}) % ${#sessions} + 1 ))
        else
            index=$(( index % ${#sessions} + 1 ))
        fi
        zellij action switch-session "${sessions[index]}"
        exit 0
    fi
done
