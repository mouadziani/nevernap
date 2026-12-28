#!/bin/sh
case "$1" in
  remove | 0) pkill -TERM -f '^/usr/bin/neversnap daemon' || true ;;
esac
