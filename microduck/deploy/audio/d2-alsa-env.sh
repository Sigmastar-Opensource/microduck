#!/bin/sh
# Source with the absolute package root in D.
export PATH="$D/bin:$PATH"
export LD_LIBRARY_PATH="$D/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export ALSA_CONFIG_DIR="$D/share/alsa"
export ALSA_CONFIG_PATH="$D/share/alsa/alsa.conf"
export ALSA_PLUGIN_DIR="$D/lib/alsa-lib"
