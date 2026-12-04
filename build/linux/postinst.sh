#!/bin/sh
# Install the polkit policy so pkexec can elevate the upload backend
# without prompting for the action ID every time.
# The policy has its own action ID, so it never replaces the one installed
# by the official GarlicTransfer package.
POLICY_NAME="com.rival960.garlictransferenhanced.policy"
POLICY_SRC="/opt/GarlicTransferEnhanced/resources/build/linux/$POLICY_NAME"
POLICY_DST="/usr/share/polkit-1/actions/$POLICY_NAME"
if [ -f "$POLICY_SRC" ]; then
    cp "$POLICY_SRC" "$POLICY_DST"
fi
