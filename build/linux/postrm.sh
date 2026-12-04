#!/bin/sh
# Debian post-remove script (see postinst.sh for the macros).
EXECUTABLE='${executable}'

if type update-alternatives >/dev/null 2>&1; then
    update-alternatives --remove "$EXECUTABLE" '/opt/${sanitizedProductName}/${executable}' || true
else
    rm -f "/usr/bin/$EXECUTABLE"
fi

# Remove the polkit policy only when the package is removed, not upgraded.
case "$1" in
    remove|purge)
        rm -f /usr/share/polkit-1/actions/com.rival960.garlictransferenhanced.policy
        ;;
esac
