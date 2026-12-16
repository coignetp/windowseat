#!/usr/bin/env bash
# Run inside an X11 session, such as xvfb-run, with Ghostty, xdotool and ImageMagick.
set -euo pipefail

binary=$(realpath "${1:-target/release/windowseat}")
output=$(realpath -m "${2:-target/linux-ghostty}")
mkdir -p "$output"
rm -f "$output/tty-before" "$output/tty-after" "$output/result"

cat > "$output/ride.sh" <<'RUN'
#!/usr/bin/env bash
set -u
before=$(stty -g)
stty size > "$2/tty-before"
"$1" --seed 1984 --still --resolution 320x180 --no-save
status=$?
stty size > "$2/tty-after"
after=$(stty -g)
printf 'status=%s\ntty_restored=%s\n' "$status" "$([[ "$before" == "$after" ]] && echo yes || echo no)" > "$2/result"
RUN

ghostty --title=Windowseat-linux-test --window-width=100 --window-height=32 \
    -e /bin/bash "$output/ride.sh" "$binary" "$output" > "$output/ghostty.log" 2>&1 &
terminal_pid=$!
trap 'kill "$terminal_pid" 2>/dev/null || true' EXIT

window=$(timeout 20 xdotool search --sync --onlyvisible --name 'Windowseat-linux-test' | head -1)
wait_for() {
    for attempt in {1..120}; do
        [[ -s "$1" ]] && return 0
        sleep 0.1
    done
    printf 'Timed out waiting for %s\n' "$1" >&2
    cat "$output/ghostty.log" >&2
    return 1
}
wait_for "$output/tty-before"

capture() {
    local frame="$1"
    for attempt in {1..60}; do
        import -window "$window" "$frame"
        local colors
        colors=$(identify -format '%k' "$frame")
        (( colors > 200 )) && return 0
        sleep 0.15
    done
    printf 'Ghostty did not display the landscape in %s\n' "$frame" >&2
    return 1
}
capture "$output/before-resize.png"
timeout 10 xdotool windowsize --sync "$window" 720 440
sleep 0.5
capture "$output/after-resize.png"
[[ $(identify -format '%wx%h' "$output/after-resize.png") == 720x440 ]]
timeout 10 xdotool windowfocus --sync "$window"
xdotool key q

wait_for "$output/result"
grep -qx 'status=0' "$output/result"
grep -qx 'tty_restored=yes' "$output/result"
[[ $(cat "$output/tty-before") != $(cat "$output/tty-after") ]]
printf 'Linux Ghostty displayed and resized Windowseat. Terminal size changed from %s to %s rows/columns. TTY restored.\n' \
    "$(xargs < "$output/tty-before")" "$(xargs < "$output/tty-after")"
