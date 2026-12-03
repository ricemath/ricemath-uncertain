set -eu
step() { :; }
have() { test "$1" != "python3"; }
python3() { printf "%s\n" "/nonexistent"; }
podchecker() { printf "%s\n" "perl/lib/Math/RiceMath/Uncertain/Error.pm pod syntax OK."; }
eval "$(sed -n '285,377p' tools/gate.sh)"
