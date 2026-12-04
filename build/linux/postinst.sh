#!/bin/sh
# Debian post-install script. electron-builder fills in the "executable" and
# "sanitizedProductName" macros; plain shell variables below use no braces.
#
# A custom afterInstall script replaces electron-builder's default one, so
# its steps are repeated here: without them chrome-sandbox is not setuid and
# Electron refuses to start where unprivileged user namespaces are blocked
# (for example Ubuntu 24.04), and no command is added to /usr/bin.

APP_DIR='/opt/${sanitizedProductName}'
EXECUTABLE='${executable}'

if type update-alternatives >/dev/null 2>&1; then
    # Remove a previous link that does not use update-alternatives.
    if [ -L "/usr/bin/$EXECUTABLE" ] && [ -e "/usr/bin/$EXECUTABLE" ] \
        && [ "$(readlink "/usr/bin/$EXECUTABLE")" != "/etc/alternatives/$EXECUTABLE" ]; then
        rm -f "/usr/bin/$EXECUTABLE"
    fi
    update-alternatives --install "/usr/bin/$EXECUTABLE" "$EXECUTABLE" "$APP_DIR/$EXECUTABLE" 100 \
        || ln -sf "$APP_DIR/$EXECUTABLE" "/usr/bin/$EXECUTABLE"
else
    ln -sf "$APP_DIR/$EXECUTABLE" "/usr/bin/$EXECUTABLE"
fi

# SUID chrome-sandbox for Electron 5+.
chmod 4755 "$APP_DIR/chrome-sandbox" || true

if command -v update-mime-database >/dev/null 2>&1; then
    update-mime-database /usr/share/mime || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications || true
fi

# Install the polkit policy so pkexec can elevate the upload backend.
# Its action ID differs from the official GarlicTransfer package's, so the
# two packages never replace each other's policy.
POLICY_NAME="com.rival960.garlictransferenhanced.policy"
POLICY_SRC="$APP_DIR/resources/build/linux/$POLICY_NAME"
POLICY_DST="/usr/share/polkit-1/actions/$POLICY_NAME"
if [ -f "$POLICY_SRC" ]; then
    cp "$POLICY_SRC" "$POLICY_DST"
fi
