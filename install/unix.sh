#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
binary=${1:-"$here/clean-copy"}
case "$(uname -s)" in
Darwin)
    service="$HOME/Library/Services/Clean Copy.workflow"
    mkdir -p "$service/Contents"
    install -m 644 "$here/mac/Info.plist" "$service/Contents/Info.plist"
    install -m 644 "$here/mac/document.wflow" "$service/Contents/document.wflow"
    # Small app bundle lets Spotlight and Finder launch the tray.
    app="$HOME/Applications/Clean Copy.app/Contents"
    mkdir -p "$app/MacOS"
    install -m 644 "$here/mac/App.plist" "$app/Info.plist"
    install -m 755 "$binary" "$app/MacOS/clean-copy"
    /System/Library/CoreServices/pbs -update || true
    ;;
Linux)
    data=${XDG_DATA_HOME:-"$HOME/.local/share"}
    bin="$HOME/.local/bin"
    mkdir -p "$bin" "$data/nautilus/scripts" "$data/kio/servicemenus" "$data/applications"
    install -m 755 "$binary" "$bin/clean-copy"
    cat > "$data/nautilus/scripts/Clean Copy" <<'SCRIPT'
#!/bin/sh
[ "$#" -eq 1 ] && [ -d "$1" ] || exit 1
exec "$HOME/.local/bin/clean-copy" copy "$1"
SCRIPT
    chmod +x "$data/nautilus/scripts/Clean Copy"
    # Desktop Exec arguments have two escaping layers. Keep HOME out of the template.
    cat > "$data/kio/servicemenus/clean-copy.desktop" <<'MENU'
[Desktop Entry]
Type=Service
MimeType=inode/directory;
X-KDE-ServiceTypes=KonqPopupMenu/Plugin
X-KDE-RequiredNumberOfUrls=1
X-KDE-Protocol=file
Actions=cleanCopy;
[Desktop Action cleanCopy]
Name=Clean Copy…
Icon=edit-copy
Exec=sh -c "exec \\"\\$HOME/.local/bin/clean-copy\\" copy \\"\\$1\\"" sh %f
MENU
    chmod +x "$data/kio/servicemenus/clean-copy.desktop"
    cat > "$data/applications/clean-copy.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Clean Copy
Icon=edit-copy
Exec=sh -c "exec \\"\\$HOME/.local/bin/clean-copy\\""
Categories=Utility;
DESKTOP
    ;;
*) echo "Unsupported desktop" >&2; exit 1 ;;
esac
echo "Installed Clean Copy. Open it from your applications for settings."

