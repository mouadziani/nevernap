#!/usr/bin/env bash
set -euo pipefail
version=${1:?version}
mkdir -p check shots
download() { gh release download "v$version" --pattern "$1" --dir check --clobber; }

case "$(uname -s)-$(uname -m)" in
  Darwin-*)
    [ "$(uname -m)" = arm64 ] && file="NeverNap_${version}_aarch64.dmg" || file="NeverNap_${version}_x64.dmg"
    download "$file"
    volume=$(hdiutil attach -nobrowse "check/$file" | grep -o '/Volumes/.*')
    ditto "$volume/NeverNap.app" /Applications/NeverNap.app
    hdiutil detach "$volume"
    codesign --verify --deep --strict /Applications/NeverNap.app
    cli=/Applications/NeverNap.app/Contents/MacOS/nevernap
    launch() { open /Applications/NeverNap.app; }
    capture() { screencapture -x shots/app.png; }
    blocked() { pmset -g assertions | grep -i nevernap; }
    app=NeverNap.app/Contents/MacOS/nevernap-desktop
    running() { pgrep -fl "$app"; }
    ;;
  Linux-*)
    file="NeverNap_${version}_amd64.deb"
    download "$file"
    sudo apt-get update -qq
    sudo apt-get install -y -qq "./check/$file" xvfb imagemagick openbox dbus-x11
    cli=/usr/bin/nevernap
    export DISPLAY=:99
    Xvfb :99 -screen 0 1280x800x24 >/dev/null 2>&1 &
    sleep 2
    openbox >/dev/null 2>&1 &
    launch() { nohup dbus-run-session /usr/bin/nevernap-desktop >shots/app.log 2>&1 </dev/null & }
    capture() { timeout 30 import -window root shots/app.png; }
    blocked() { systemd-inhibit --list --no-pager | grep -i nevernap; }
    running() { pgrep -fl nevernap-desktop; }
    ;;
  *)
    [ "${RUNNER_ARCH:-X64}" = ARM64 ] && file="NeverNap_${version}_arm64-setup.exe" || file="NeverNap_${version}_x64-setup.exe"
    download "$file"
    powershell -Command "Start-Process -Wait 'check/$file' '/S'"
    folder="$(cygpath "$LOCALAPPDATA")/NeverNap"
    ls "$folder"
    cli="$folder/nevernap.exe"
    launch() { powershell -Command "(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2; Start-Process '$(cygpath -w "$folder/nevernap-desktop.exe")'"; }
    capture() { powershell -Command "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \$b=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; \$i=New-Object System.Drawing.Bitmap \$b.Width,\$b.Height; [System.Drawing.Graphics]::FromImage(\$i).CopyFromScreen(0,0,0,0,\$i.Size); \$i.Save('shots/app.png')"; }
    blocked() { powershell -Command "powercfg /requests" | tee requests.txt; grep -i nevernap requests.txt; }
    running() { tasklist | grep -i nevernap-desktop; }
    ;;
esac

"$cli" version | tee version.txt
grep -F "$version" version.txt
"$cli" doctor || true
"$cli" start --duration 10m --name "Release check"
"$cli" status
blocked
launch
sleep 12
running
capture
"$cli" run -- "$cli" version
"$cli" stop --all
sleep 3
if blocked; then echo "Sleep is still blocked after stopping" && exit 1; fi
echo "Release $version works on $(uname -sm)"
