#!/usr/bin/env bash
# Two-pass linear loudness normalization to -16 LUFS / -1.5 dBTP: loudnorm.sh in.wav out.wav
set -euo pipefail
m=$(ffmpeg -hide_banner -i "$1" -af loudnorm=I=-16:TP=-1.5:LRA=11:print_format=json -f null - 2>&1 | sed -n '/^{/,/^}/p')
g() { python3 -c "import json,sys; print(json.loads(sys.stdin.read())['$1'])" <<<"$m"; }
ffmpeg -y -hide_banner -loglevel error -i "$1" -af "loudnorm=I=-16:TP=-1.5:LRA=11:linear=true:measured_I=$(g input_i):measured_TP=$(g input_tp):measured_LRA=$(g input_lra):measured_thresh=$(g input_thresh):offset=$(g target_offset)" -ar 48000 "$2"
