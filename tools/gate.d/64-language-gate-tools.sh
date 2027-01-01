set -eu

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

for entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
  script=${entry%%:*}
  tool=${entry#*:}
  output_file="$PWD/target/language-gate-tools/$script.out"
  status_file="$PWD/target/language-gate-tools/$script.status"
  script_path="$PWD/$script/gate.sh"

  set +e
  PATH="$bin" bash "$script_path" >"$output_file" 2>&1
  status=$?
  set -e
  printf '%s\n' "$status" >"$status_file"

  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output_file"; then
    printf 'language gate tool check failed for %s (status %s)\n' "$script" "$status" >&2
    cat "$output_file" >&2
    exit 1
  fi
  if grep -n 'S[K]IPPED' "$script_path"; then
    printf 'language gate script %s contains a skipped check\n' "$script" >&2
    exit 1
  fi
done

printf 'language gate scripts stop with their named missing tool\n'
